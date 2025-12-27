use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::console_core::context::Context;
use crate::console_core::schema::user::UserRole;
use crate::console_core::util::log::Log;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountProperties {
    pub account_id: String,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicProperties {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProperties {
    pub user_id: String,
    pub workspace_id: String,
    pub account_id: String,
    pub role: UserRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemProperties {
    pub workspace_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "properties")]
pub enum ActorInfo {
    #[serde(rename = "account")]
    Account(AccountProperties),
    #[serde(rename = "public")]
    Public(PublicProperties),
    #[serde(rename = "user")]
    User(UserProperties),
    #[serde(rename = "system")]
    System(SystemProperties),
}

pub struct Actor;

static ACTOR_CONTEXT: once_cell::sync::Lazy<Context<ActorInfo>> = once_cell::sync::Lazy::new(|| {
    Context::new()
});

impl Actor {
    pub fn provide<F, R>(actor_info: ActorInfo, callback: F) -> R
    where
        F: FnOnce() -> R,
    {
        let log = Log::create().tag("namespace", "actor");

        ACTOR_CONTEXT.provide(actor_info.clone(), || {
            Log::provide(actor_info_to_log_properties(&actor_info), || {
                log.info("provided");
                callback()
            })
        })
    }

    pub fn assert<T>(expected_type: &str) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: TryFrom<ActorInfo>,
    {
        let actor = ACTOR_CONTEXT.use_context();
        match T::try_from(actor.clone()) {
            Ok(result) => Ok(result),
            Err(_) => Err(format!("Expected actor type {}, got {:?}", expected_type, actor).into()),
        }
    }

    pub fn assert_admin() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if Self::user_role()? == UserRole::Admin {
            Ok(())
        } else {
            Err("Action not allowed. Ask your workspace admin to perform this action.".into())
        }
    }

    pub fn workspace() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let actor = ACTOR_CONTEXT.use_context();
        match actor {
            ActorInfo::User(props) => Ok(props.workspace_id),
            ActorInfo::System(props) => Ok(props.workspace_id),
            _ => Err(format!("actor of type {:?} is not associated with a workspace", actor).into()),
        }
    }

    pub fn account() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let actor = ACTOR_CONTEXT.use_context();
        match actor {
            ActorInfo::Account(props) => Ok(props.account_id),
            ActorInfo::User(props) => Ok(props.account_id),
            _ => Err(format!("actor of type {:?} is not associated with an account", actor).into()),
        }
    }

    pub fn user_id() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let user: UserProperties = Self::assert("user")?;
        Ok(user.user_id)
    }

    pub fn user_role() -> Result<UserRole, Box<dyn std::error::Error + Send + Sync>> {
        let user: UserProperties = Self::assert("user")?;
        Ok(user.role)
    }
}

impl TryFrom<ActorInfo> for AccountProperties {
    type Error = ();
    fn try_from(value: ActorInfo) -> Result<Self, Self::Error> {
        match value {
            ActorInfo::Account(props) => Ok(props),
            _ => Err(()),
        }
    }
}

impl TryFrom<ActorInfo> for UserProperties {
    type Error = ();
    fn try_from(value: ActorInfo) -> Result<Self, Self::Error> {
        match value {
            ActorInfo::User(props) => Ok(props),
            _ => Err(()),
        }
    }
}

fn actor_info_to_log_properties(actor_info: &ActorInfo) -> HashMap<String, String> {
    let mut props = HashMap::new();
    match actor_info {
        ActorInfo::Account(AccountProperties { account_id, email }) => {
            props.insert("account_id".to_string(), account_id.clone());
            props.insert("email".to_string(), email.clone());
        }
        ActorInfo::User(UserProperties { user_id, workspace_id, account_id, .. }) => {
            props.insert("user_id".to_string(), user_id.clone());
            props.insert("workspace_id".to_string(), workspace_id.clone());
            props.insert("account_id".to_string(), account_id.clone());
        }
        ActorInfo::System(SystemProperties { workspace_id }) => {
            props.insert("workspace_id".to_string(), workspace_id.clone());
        }
        ActorInfo::Public(_) => {}
    }
    props
}
