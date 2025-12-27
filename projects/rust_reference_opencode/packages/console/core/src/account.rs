use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use validator::Validate;
use crate::console_core::util::fn::{create_fn, FnWrapper};
use crate::console_core::drizzle::Database;
use crate::console_core::identifier::Identifier;
use crate::console_core::schema::account::AccountTable;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateAccountInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

#[derive(Queryable, Insertable, Debug, Clone)]
#[table_name = "account"]
pub struct AccountRecord {
    pub id: String,
    pub time_created: chrono::NaiveDateTime,
    pub time_updated: chrono::NaiveDateTime,
    pub time_deleted: Option<chrono::NaiveDateTime>,
}

pub struct Account;

impl Account {
    pub fn create() -> FnWrapper<CreateAccountInput, impl std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send> {
        create_fn(
            |input: &CreateAccountInput| -> Result<CreateAccountInput, Box<dyn std::error::Error + Send + Sync>> {
                input.validate()?;
                Ok(input.clone())
            },
            |input: CreateAccountInput| async move {
                Database::use_db(|conn| {
                    let id = input.id.unwrap_or_else(|| Identifier::create(false, None));

                    let new_account = AccountRecord {
                        id: id.clone(),
                        time_created: chrono::Utc::now().naive_utc(),
                        time_updated: chrono::Utc::now().naive_utc(),
                        time_deleted: None,
                    };

                    diesel::insert_into(AccountTable::table)
                        .values(&new_account)
                        .execute(conn)?;

                    Ok(id)
                }).await
            }
        )
    }

    pub fn from_id() -> FnWrapper<String, impl std::future::Future<Output = Result<Option<AccountRecord>, Box<dyn std::error::Error + Send + Sync>>> + Send> {
        create_fn(
            |input: &String| -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
                if input.is_empty() {
                    return Err("Account ID cannot be empty".into());
                }
                Ok(input.clone())
            },
            |id: String| async move {
                Database::use_db(|conn| {
                    AccountTable::table
                        .filter(AccountTable::id.eq(&id))
                        .first::<AccountRecord>(conn)
                        .optional()
                }).await
            }
        )
    }
}
