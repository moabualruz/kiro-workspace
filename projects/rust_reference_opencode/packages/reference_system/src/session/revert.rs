use serde::{Deserialize, Serialize};
use crate::id::id::Identifier;
use crate::snapshot::Snapshot;
use crate::session::message_v2::MessageV2;
use crate::session::Session;
use crate::util::log::Log;
use crate::storage::storage::Storage;
use crate::bus::Bus;
use crate::session::prompt::SessionPrompt;

pub mod SessionRevert {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create(&serde_json::json!({"service": "session.revert"}));
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RevertInput {
        pub session_id: String,
        pub message_id: String,
        pub part_id: Option<String>,
    }

    pub async fn revert(input: &RevertInput) -> Result<Session::Info, Box<dyn std::error::Error + Send + Sync>> {
        SessionPrompt::assert_not_busy(&input.session_id)?;
        let all = Session::messages(&serde_json::json!({"sessionID": &input.session_id})).await?;
        let mut last_user: Option<MessageV2::User> = None;
        let session = Session::get(&input.session_id).await?;

        let mut revert: Option<Session::RevertInfo> = None;
        let mut patches: Vec<Snapshot::Patch> = Vec::new();
        
        for msg in &all {
            match &msg.info {
                MessageV2::Info::User(user_info) => {
                    last_user = Some(user_info.clone());
                }
                _ => {}
            }
            
            let mut remaining = Vec::new();
            for part in &msg.parts {
                if revert.is_some() {
                    if let MessageV2::Part::Patch(patch_part) = part {
                        patches.push(patch_part.clone());
                    }
                    continue;
                }

                let msg_id = match &msg.info {
                    MessageV2::Info::User(u) => &u.base.id,
                    MessageV2::Info::Assistant(a) => &a.base.id,
                };

                let part_id = match part {
                    MessageV2::Part::Text(p) => &p.base.id,
                    MessageV2::Part::Subtask(p) => &p.base.id,
                    MessageV2::Part::Reasoning(p) => &p.base.id,
                    MessageV2::Part::File(p) => &p.base.id,
                    MessageV2::Part::Tool(p) => &p.base.id,
                    MessageV2::Part::StepStart(p) => &p.base.id,
                    MessageV2::Part::StepFinish(p) => &p.base.id,
                    MessageV2::Part::Snapshot(p) => &p.base.id,
                    MessageV2::Part::Patch(p) => &p.base.id,
                    MessageV2::Part::Agent(p) => &p.base.id,
                    MessageV2::Part::Retry(p) => &p.base.id,
                    MessageV2::Part::Compaction(p) => &p.base.id,
                };

                if (msg_id == &input.message_id && input.part_id.is_none()) || 
                   input.part_id.as_ref() == Some(part_id) {
                    // if no useful parts left in message, same as reverting whole message
                    let has_useful_parts = remaining.iter().any(|item: &MessageV2::Part| {
                        matches!(item, MessageV2::Part::Text(_) | MessageV2::Part::Tool(_))
                    });
                    let final_part_id = if has_useful_parts { input.part_id.clone() } else { None };
                    
                    let revert_message_id = if final_part_id.is_none() {
                        if let Some(ref user) = last_user {
                            user.base.id.clone()
                        } else {
                            msg_id.clone()
                        }
                    } else {
                        msg_id.clone()
                    };
                    
                    revert = Some(Session::RevertInfo {
                        message_id: revert_message_id,
                        part_id: final_part_id,
                        snapshot: None,
                        diff: None,
                    });
                }
                remaining.push(part.clone());
            }
        }

        if let Some(mut revert_info) = revert {
            let session = Session::get(&input.session_id).await?;
            revert_info.snapshot = session.revert.as_ref().and_then(|r| r.snapshot.clone())
                .or_else(|| Some(Snapshot::track()));
            Snapshot::revert(&patches).await?;
            if let Some(ref snapshot) = revert_info.snapshot {
                revert_info.diff = Some(Snapshot::diff(snapshot).await?);
            }
            return Session::update(&input.session_id, |draft| {
                draft.revert = Some(revert_info);
            }).await;
        }
        Ok(session)
    }

    pub async fn unrevert(input: &serde_json::Value) -> Result<Session::Info, Box<dyn std::error::Error + Send + Sync>> {
        let session_id = input["sessionID"].as_str().unwrap();
        LOG.info("unreverting", input);
        SessionPrompt::assert_not_busy(session_id)?;
        let session = Session::get(session_id).await?;
        if session.revert.is_none() {
            return Ok(session);
        }
        if let Some(ref revert) = session.revert {
            if let Some(ref snapshot) = revert.snapshot {
                Snapshot::restore(snapshot).await?;
            }
        }
        let next = Session::update(session_id, |draft| {
            draft.revert = None;
        }).await?;
        Ok(next)
    }

    pub async fn cleanup(session: &Session::Info) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if session.revert.is_none() {
            return Ok(());
        }
        let session_id = &session.id;
        let msgs = Session::messages(&serde_json::json!({"sessionID": session_id})).await?;
        let message_id = session.revert.as_ref().unwrap().message_id.clone();
        
        // Split messages at the revert point
        let mut preserve = Vec::new();
        let mut remove = Vec::new();
        let mut found_split = false;
        
        for msg in msgs {
            let msg_id = match &msg.info {
                MessageV2::Info::User(u) => &u.base.id,
                MessageV2::Info::Assistant(a) => &a.base.id,
            };
            
            if !found_split && msg_id == &message_id {
                found_split = true;
            }
            
            if found_split {
                remove.push(msg);
            } else {
                preserve.push(msg);
            }
        }
        
        for msg in remove {
            let msg_id = match &msg.info {
                MessageV2::Info::User(u) => &u.base.id,
                MessageV2::Info::Assistant(a) => &a.base.id,
            };
            Storage::remove(&["message", session_id, msg_id]).await?;
            Bus::publish("message.removed", &serde_json::json!({
                "sessionID": session_id,
                "messageID": msg_id
            })).await?;
        }
        
        if let Some(ref revert) = session.revert {
            if let Some(ref part_id) = revert.part_id {
                if let Some(last) = preserve.last_mut() {
                    let last_msg_id = match &last.info {
                        MessageV2::Info::User(u) => &u.base.id,
                        MessageV2::Info::Assistant(a) => &a.base.id,
                    };
                    
                    // Split parts at the revert point
                    let mut found_part_split = false;
                    let mut parts_to_remove = Vec::new();
                    
                    for part in &last.parts {
                        let current_part_id = match part {
                            MessageV2::Part::Text(p) => &p.base.id,
                            MessageV2::Part::Subtask(p) => &p.base.id,
                            MessageV2::Part::Reasoning(p) => &p.base.id,
                            MessageV2::Part::File(p) => &p.base.id,
                            MessageV2::Part::Tool(p) => &p.base.id,
                            MessageV2::Part::StepStart(p) => &p.base.id,
                            MessageV2::Part::StepFinish(p) => &p.base.id,
                            MessageV2::Part::Snapshot(p) => &p.base.id,
                            MessageV2::Part::Patch(p) => &p.base.id,
                            MessageV2::Part::Agent(p) => &p.base.id,
                            MessageV2::Part::Retry(p) => &p.base.id,
                            MessageV2::Part::Compaction(p) => &p.base.id,
                        };
                        
                        if !found_part_split && current_part_id == part_id {
                            found_part_split = true;
                        }
                        
                        if found_part_split {
                            parts_to_remove.push(current_part_id.clone());
                        }
                    }
                    
                    for remove_part_id in parts_to_remove {
                        Storage::remove(&["part", last_msg_id, &remove_part_id]).await?;
                        Bus::publish("message.part.removed", &serde_json::json!({
                            "sessionID": session_id,
                            "messageID": last_msg_id,
                            "partID": remove_part_id
                        })).await?;
                    }
                }
            }
        }
        
        Session::update(session_id, |draft| {
            draft.revert = None;
        }).await?;
        
        Ok(())
    }
}
