use crate::bus::bus_event::BusEvent;
use crate::bus::Bus;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono;
use regex;
use crate::config::config::Config;
use crate::flag::flag::Flag;
use crate::id::id::Identifier;
use crate::installation::Installation;
use crate::storage::storage::Storage;
use crate::util::log::Log;
use crate::session::message_v2::MessageV2;
use crate::project::instance::Instance;
use crate::session::prompt::SessionPrompt;
use crate::util::fn::fn_wrapper;
use crate::command::Command;
use crate::snapshot::Snapshot;
use crate::provider::provider::Provider;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageModelUsage {
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    pub cached_input_tokens: Option<i64>,
    pub reasoning_tokens: Option<i64>,
}

pub mod Session {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create(&serde_json::json!({"service": "session"}));
    }

    const PARENT_TITLE_PREFIX: &str = "New session - ";
    const CHILD_TITLE_PREFIX: &str = "Child session - ";

    fn create_default_title(is_child: bool) -> String {
        let prefix = if is_child { CHILD_TITLE_PREFIX } else { PARENT_TITLE_PREFIX };
        format!("{}{}", prefix, chrono::Utc::now().to_rfc3339())
    }

    pub fn is_default_title(title: &str) -> bool {
        let pattern = format!("^({}|{})\\d{{4}}-\\d{{2}}-\\d{{2}}T\\d{{2}}:\\d{{2}}:\\d{{2}}\\.\\d{{3}}Z$", PARENT_TITLE_PREFIX, CHILD_TITLE_PREFIX);
        regex::Regex::new(&pattern).unwrap().is_match(title)
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Info {
        pub id: String,
        pub project_id: String,
        pub directory: String,
        pub parent_id: Option<String>,
        pub summary: Option<Summary>,
        pub share: Option<Share>,
        pub title: String,
        pub version: String,
        pub time: Time,
        pub revert: Option<Revert>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Summary {
        pub additions: i64,
        pub deletions: i64,
        pub files: i64,
        pub diffs: Option<Vec<Snapshot::FileDiff>>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Share {
        pub url: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Time {
        pub created: i64,
        pub updated: i64,
        pub compacting: Option<i64>,
        pub archived: Option<i64>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Revert {
        pub message_id: String,
        pub part_id: Option<String>,
        pub snapshot: Option<String>,
        pub diff: Option<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ShareInfo {
        pub secret: String,
        pub url: String,
    }

    pub mod Event {
        use super::*;

        pub const CREATED: &str = "session.created";
        pub const UPDATED: &str = "session.updated";
        pub const DELETED: &str = "session.deleted";
        pub const DIFF: &str = "session.diff";
        pub const ERROR: &str = "session.error";

        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct CreatedData {
            pub info: Info,
        }

        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct UpdatedData {
            pub info: Info,
        }

        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct DeletedData {
            pub info: Info,
        }

        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct DiffData {
            pub session_id: String,
            pub diff: Vec<Snapshot::FileDiff>,
        }

        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct ErrorData {
            pub session_id: Option<String>,
            pub error: MessageV2::AssistantError,
        }
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CreateInput {
        pub parent_id: Option<String>,
        pub title: Option<String>,
    }

    pub async fn create(input: Option<CreateInput>) -> Result<Info, Box<dyn std::error::Error>> {
        create_next(CreateNextInput {
            parent_id: input.as_ref().and_then(|i| i.parent_id.clone()),
            directory: Instance::directory().await,
            title: input.as_ref().and_then(|i| i.title.clone()),
            ..Default::default()
        }).await
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ForkInput {
        pub session_id: String,
        pub message_id: Option<String>,
    }

    pub async fn fork(input: ForkInput) -> Result<Info, Box<dyn std::error::Error>> {
        let session = create_next(CreateNextInput {
            directory: Instance::directory().await,
            ..Default::default()
        }).await?;

        let msgs = messages(MessagesInput {
            session_id: input.session_id,
            limit: None,
        }).await?;

        for msg in msgs {
            if let Some(message_id) = &input.message_id {
                if msg.info.id >= *message_id {
                    break;
                }
            }

            let cloned = update_message(MessageV2::Info {
                id: Identifier::ascending("message"),
                session_id: session.id.clone(),
                ..msg.info
            }).await?;

            for part in msg.parts {
                update_part(MessageV2::Part {
                    id: Identifier::ascending("part"),
                    message_id: cloned.id.clone(),
                    session_id: session.id.clone(),
                    ..part
                }).await?;
            }
        }

        Ok(session)
    }

    pub async fn touch(session_id: String) -> Result<(), Box<dyn std::error::Error>> {
        update(session_id, |draft: &mut Info| {
            draft.time.updated = chrono::Utc::now().timestamp_millis();
        }).await
    }

    #[derive(Debug, Clone, Default)]
    pub struct CreateNextInput {
        pub id: Option<String>,
        pub title: Option<String>,
        pub parent_id: Option<String>,
        pub directory: String,
    }

    pub async fn create_next(input: CreateNextInput) -> Result<Info, Box<dyn std::error::Error>> {
        let result = Info {
            id: Identifier::descending("session", input.id),
            version: Installation::VERSION.to_string(),
            project_id: Instance::project().await.id,
            directory: input.directory,
            parent_id: input.parent_id,
            title: input.title.unwrap_or_else(|| create_default_title(input.parent_id.is_some())),
            time: Time {
                created: chrono::Utc::now().timestamp_millis(),
                updated: chrono::Utc::now().timestamp_millis(),
                compacting: None,
                archived: None,
            },
            summary: None,
            share: None,
            revert: None,
        };

        LOG.info("created", &serde_json::to_value(&result)?);

        Storage::write(&["session", &Instance::project().await.id, &result.id], &result).await?;

        Bus::publish(Event::CREATED, Event::CreatedData { info: result.clone() }).await?;

        let cfg = Config::get().await?;
        if result.parent_id.is_none() && (Flag::OPENCODE_AUTO_SHARE || cfg.share == "auto") {
            let share_result = share(result.id.clone()).await;
            if let Ok(share_info) = share_result {
                update(result.id.clone(), |draft: &mut Info| {
                    draft.share = Some(Share { url: share_info.url });
                }).await?;
            }
            // Silently ignore sharing errors during session creation
        }

        Bus::publish(Event::UPDATED, Event::UpdatedData { info: result.clone() }).await?;

        Ok(result)
    }

    pub async fn get(id: String) -> Result<Info, Box<dyn std::error::Error>> {
        let read = Storage::read::<Info>(&["session", &Instance::project().await.id, &id]).await?;
        Ok(read)
    }

    pub async fn get_share(id: String) -> Result<Option<ShareInfo>, Box<dyn std::error::Error>> {
        Storage::read::<ShareInfo>(&["share", &id]).await.ok()
    }

    pub async fn share(id: String) -> Result<ShareInfo, Box<dyn std::error::Error>> {
        let cfg = Config::get().await?;
        if cfg.share == "disabled" {
            return Err("Sharing is disabled in configuration".into());
        }

        // Import ShareNext dynamically
        use crate::share::share_next::ShareNext;
        let share = ShareNext::create(id).await?;

        update(id, |draft: &mut Info| {
            draft.share = Some(Share { url: share.url.clone() });
        }).await?;

        Ok(share)
    }

    pub async fn unshare(id: String) -> Result<(), Box<dyn std::error::Error>> {
        // Use ShareNext to remove the share
        use crate::share::share_next::ShareNext;
        ShareNext::remove(id.clone()).await?;

        update(id, |draft: &mut Info| {
            draft.share = None;
        }).await
    }

    pub async fn update<F>(id: String, editor: F) -> Result<Info, Box<dyn std::error::Error>>
    where
        F: FnOnce(&mut Info),
    {
        let project = Instance::project().await;
        let result = Storage::update::<Info, _>(&["session", &project.id, &id], |draft| {
            editor(draft);
            draft.time.updated = chrono::Utc::now().timestamp_millis();
        }).await?;

        Bus::publish(Event::UPDATED, Event::UpdatedData { info: result.clone() }).await?;

        Ok(result)
    }

    pub async fn diff(session_id: String) -> Result<Vec<Snapshot::FileDiff>, Box<dyn std::error::Error>> {
        let diffs = Storage::read::<Vec<Snapshot::FileDiff>>(&["session_diff", &session_id]).await?;
        Ok(diffs.unwrap_or_default())
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MessagesInput {
        pub session_id: String,
        pub limit: Option<usize>,
    }

    pub async fn messages(input: MessagesInput) -> Result<Vec<MessageV2::WithParts>, Box<dyn std::error::Error>> {
        let mut result = Vec::new();
        let mut stream = MessageV2::stream(input.session_id).await?;

        while let Some(msg) = stream.next().await {
            if let Some(limit) = input.limit {
                if result.len() >= limit {
                    break;
                }
            }
            result.push(msg);
        }

        result.reverse();
        Ok(result)
    }

    pub async fn list() -> Result<impl Iterator<Item = Result<Info, Box<dyn std::error::Error>>>, Box<dyn std::error::Error>> {
        let project = Instance::project().await;
        let items = Storage::list(&["session", &project.id]).await?;
        let iter = items.into_iter().map(|item| Storage::read::<Info>(&item));
        Ok(iter)
    }

    pub async fn children(parent_id: String) -> Result<Vec<Info>, Box<dyn std::error::Error>> {
        let project = Instance::project().await;
        let mut result = Vec::new();
        let items = Storage::list(&["session", &project.id]).await?;

        for item in items {
            let session = Storage::read::<Info>(&item).await?;
            if session.parent_id.as_ref() != Some(&parent_id) {
                continue;
            }
            result.push(session);
        }

        Ok(result)
    }

    pub async fn remove(session_id: String) -> Result<(), Box<dyn std::error::Error>> {
        let project = Instance::project().await;
        let result: Result<(), Box<dyn std::error::Error>> = async {
            let session = get(session_id.clone()).await?;
            let children_list = children(session_id.clone()).await?;
            for child in children_list {
                Box::pin(remove(child.id)).await?;
            }
            let _ = unshare(session_id.clone()).await; // Ignore errors

            let messages = Storage::list(&["message", &session_id]).await?;
            for msg in messages {
                let parts = Storage::list(&["part", &msg.last().unwrap()]).await?;
                for part in parts {
                    Storage::remove(&part).await?;
                }
                Storage::remove(&msg).await?;
            }

            Storage::remove(&["session", &project.id, &session_id]).await?;
            Bus::publish(Event::DELETED, Event::DeletedData { info: session }).await?;
            Ok(())
        }.await;

        match result {
            Ok(_) => Ok(()),
            Err(e) => {
                LOG.error(&serde_json::to_value(&e)?);
                Ok(()) // Return Ok to match TypeScript behavior
            }
        }
    }

    pub async fn update_message(msg: MessageV2::Info) -> Result<MessageV2::Info, Box<dyn std::error::Error>> {
        Storage::write(&["message", &msg.session_id, &msg.id], &msg).await?;
        Bus::publish(MessageV2::Event::UPDATED, MessageV2::Event::UpdatedData { info: msg.clone() }).await?;
        Ok(msg)
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RemoveMessageInput {
        pub session_id: String,
        pub message_id: String,
    }

    pub async fn remove_message(input: RemoveMessageInput) -> Result<String, Box<dyn std::error::Error>> {
        Storage::remove(&["message", &input.session_id, &input.message_id]).await?;
        Bus::publish(MessageV2::Event::REMOVED, MessageV2::Event::RemovedData {
            session_id: input.session_id,
            message_id: input.message_id.clone(),
        }).await?;
        Ok(input.message_id)
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RemovePartInput {
        pub session_id: String,
        pub message_id: String,
        pub part_id: String,
    }

    pub async fn remove_part(input: RemovePartInput) -> Result<String, Box<dyn std::error::Error>> {
        Storage::remove(&["part", &input.message_id, &input.part_id]).await?;
        Bus::publish(MessageV2::Event::PART_REMOVED, MessageV2::Event::PartRemovedData {
            session_id: input.session_id,
            message_id: input.message_id,
            part_id: input.part_id.clone(),
        }).await?;
        Ok(input.part_id)
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(untagged)]
    pub enum UpdatePartInput {
        Part(MessageV2::Part),
        TextPartWithDelta { part: MessageV2::TextPart, delta: String },
        ReasoningPartWithDelta { part: MessageV2::ReasoningPart, delta: String },
    }

    pub async fn update_part(input: UpdatePartInput) -> Result<MessageV2::Part, Box<dyn std::error::Error>> {
        let (part, delta) = match input {
            UpdatePartInput::Part(p) => (p, None),
            UpdatePartInput::TextPartWithDelta { part, delta } => (MessageV2::Part::Text(part), Some(delta)),
            UpdatePartInput::ReasoningPartWithDelta { part, delta } => (MessageV2::Part::Reasoning(part), Some(delta)),
        };

        Storage::write(&["part", &part.message_id(), &part.id()], &part).await?;
        Bus::publish(MessageV2::Event::PART_UPDATED, MessageV2::Event::PartUpdatedData {
            part: part.clone(),
            delta,
        }).await?;
        Ok(part)
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct GetUsageInput {
        pub model: Provider::Model,
        pub usage: LanguageModelUsage,
        pub metadata: Option<HashMap<String, serde_json::Value>>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UsageResult {
        pub cost: f64,
        pub tokens: TokenCounts,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TokenCounts {
        pub input: i64,
        pub output: i64,
        pub reasoning: i64,
        pub cache: CacheTokens,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CacheTokens {
        pub write: i64,
        pub read: i64,
    }

    pub fn get_usage(input: GetUsageInput) -> UsageResult {
        let cached_input_tokens = input.usage.cached_input_tokens.unwrap_or(0);
        let excludes_cached_tokens = input.metadata.as_ref()
            .map(|m| m.contains_key("anthropic") || m.contains_key("bedrock"))
            .unwrap_or(false);
        let adjusted_input_tokens = if excludes_cached_tokens {
            input.usage.input_tokens.unwrap_or(0)
        } else {
            input.usage.input_tokens.unwrap_or(0) - cached_input_tokens
        };

        let safe = |value: i64| value;

        let tokens = TokenCounts {
            input: safe(adjusted_input_tokens),
            output: safe(input.usage.output_tokens.unwrap_or(0)),
            reasoning: safe(input.usage.reasoning_tokens.unwrap_or(0)),
            cache: CacheTokens {
                write: safe(
                    input.metadata.as_ref()
                        .and_then(|m| m.get("anthropic"))
                        .and_then(|a| a.get("cacheCreationInputTokens"))
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0)
                ),
                read: safe(cached_input_tokens),
            },
        };

        let cost_info = if input.model.cost.as_ref()
            .and_then(|c| c.experimental_over_200k.as_ref())
            .is_some() && tokens.input + tokens.cache.read > 200_000
        {
            input.model.cost.as_ref().unwrap().experimental_over_200k.as_ref().unwrap()
        } else {
            input.model.cost.as_ref()
        };

        let cost = if let Some(cost_info) = cost_info {
            let mut total = Decimal::ZERO;
            total += Decimal::from(tokens.input) * Decimal::from(cost_info.input.unwrap_or(0)) / Decimal::from(1_000_000);
            total += Decimal::from(tokens.output) * Decimal::from(cost_info.output.unwrap_or(0)) / Decimal::from(1_000_000);
            total += Decimal::from(tokens.cache.read) * Decimal::from(cost_info.cache.as_ref().and_then(|c| c.read).unwrap_or(0)) / Decimal::from(1_000_000);
            total += Decimal::from(tokens.cache.write) * Decimal::from(cost_info.cache.as_ref().and_then(|c| c.write).unwrap_or(0)) / Decimal::from(1_000_000);
            // TODO: update models.dev to have better pricing model, for now:
            // charge reasoning tokens at the same rate as output tokens
            total += Decimal::from(tokens.reasoning) * Decimal::from(cost_info.output.unwrap_or(0)) / Decimal::from(1_000_000);
            total.to_f64().unwrap_or(0.0)
        } else {
            0.0
        };

        UsageResult { cost, tokens }
    }

    #[derive(Debug, Clone)]
    pub struct BusyError {
        pub session_id: String,
    }

    impl std::fmt::Display for BusyError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "Session {} is busy", self.session_id)
        }
    }

    impl std::error::Error for BusyError {}

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct InitializeInput {
        pub session_id: String,
        pub model_id: String,
        pub provider_id: String,
        pub message_id: String,
    }

    pub async fn initialize(input: InitializeInput) -> Result<(), Box<dyn std::error::Error>> {
        SessionPrompt::command(SessionPrompt::CommandInput {
            session_id: input.session_id,
            message_id: input.message_id,
            model: format!("{}/{}", input.provider_id, input.model_id),
            command: Command::Default::INIT,
            arguments: String::new(),
        }).await
    }
}
