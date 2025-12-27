use serde::{Deserialize, Serialize};
use validator::Validate;
use diesel::prelude::*;
use crate::console_core::drizzle::Database;
use crate::console_core::schema::billing::{BillingTable, PaymentTable, UsageTable};
use crate::console_core::actor::Actor;
use crate::console_core::util::fn::{create_fn, FnWrapper};
use crate::console_core::identifier::Identifier;
use crate::console_core::util::price::cents_to_micro_cents;
use crate::console_core::user::User;
use crate::console_resource::Resource;

pub struct Billing;

impl Billing {
    pub const ITEM_CREDIT_NAME: &str = "opencode credits";
    pub const ITEM_FEE_NAME: &str = "processing fee";
    pub const RELOAD_AMOUNT: i64 = 20;
    pub const RELOAD_AMOUNT_MIN: i64 = 10;
    pub const RELOAD_TRIGGER: i64 = 5;
    pub const RELOAD_TRIGGER_MIN: i64 = 5;

    pub async fn get() -> Result<BillingInfo, Box<dyn std::error::Error + Send + Sync>> {
        Database::use_db(|conn| {
            BillingTable::table
                .filter(BillingTable::workspace_id.eq(&Actor::workspace()?))
                .select((
                    BillingTable::customer_id,
                    BillingTable::payment_method_id,
                    BillingTable::payment_method_type,
                    BillingTable::payment_method_last4,
                    BillingTable::balance,
                    BillingTable::reload,
                    BillingTable::reload_amount,
                    BillingTable::reload_trigger,
                    BillingTable::monthly_limit,
                    BillingTable::monthly_usage,
                    BillingTable::time_monthly_usage_updated,
                    BillingTable::reload_error,
                    BillingTable::time_reload_error,
                ))
                .first::<BillingInfo>(conn)
        }).await
    }

    pub async fn payments() -> Result<Vec<PaymentRecord>, Box<dyn std::error::Error + Send + Sync>> {
        Database::use_db(|conn| {
            PaymentTable::table
                .filter(PaymentTable::workspace_id.eq(&Actor::workspace()?))
                .order(PaymentTable::time_created.desc())
                .limit(100)
                .load::<PaymentRecord>(conn)
        }).await
    }

    pub async fn usages(page: i64, page_size: i64) -> Result<Vec<UsageRecord>, Box<dyn std::error::Error + Send + Sync>> {
        Database::use_db(|conn| {
            UsageTable::table
                .filter(UsageTable::workspace_id.eq(&Actor::workspace()?))
                .order(UsageTable::time_created.desc())
                .limit(page_size)
                .offset(page * page_size)
                .load::<UsageRecord>(conn)
        }).await
    }

    pub fn calculate_fee_in_cents(amount: i64) -> i64 {
        // math: x = total - (total * 0.044 + 0.30)
        // math: x = total * (1-0.044) - 0.30
        // math: (x + 0.30) / 0.956 = total
        (((amount as f64 + 30.0) / 0.956) * 0.044 + 30.0).round() as i64
    }

    pub async fn reload() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Simplified - full implementation would require Stripe SDK integration
        // This is a placeholder for the complex Stripe invoice/payment logic
        println!("Billing reload functionality - requires Stripe SDK integration");
        Ok(())
    }

    pub fn set_monthly_limit() -> FnWrapper<i64, impl std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send> {
        create_fn(
            |input: &i64| -> Result<i64, Box<dyn std::error::Error + Send + Sync>> {
                Ok(*input)
            },
            |limit: i64| async move {
                Database::use_db(|conn| {
                    diesel::update(BillingTable::table)
                        .filter(BillingTable::workspace_id.eq(&Actor::workspace()?))
                        .set(BillingTable::monthly_limit.eq(limit))
                        .execute(conn)
                }).await?;
                Ok(())
            }
        )
    }

    pub fn generate_checkout_url() -> FnWrapper<CheckoutInput, impl std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send> {
        create_fn(
            |input: &CheckoutInput| -> Result<CheckoutInput, Box<dyn std::error::Error + Send + Sync>> {
                input.validate()?;
                Ok(input.clone())
            },
            |input: CheckoutInput| async move {
                // Simplified - requires full Stripe Checkout integration
                println!("Generate checkout URL - requires Stripe SDK integration");
                Ok("https://checkout.stripe.com/placeholder".to_string())
            }
        )
    }

    pub fn generate_session_url() -> FnWrapper<SessionInput, impl std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send> {
        create_fn(
            |input: &SessionInput| -> Result<SessionInput, Box<dyn std::error::Error + Send + Sync>> {
                input.validate()?;
                Ok(input.clone())
            },
            |input: SessionInput| async move {
                // Simplified - requires Stripe Billing Portal integration
                println!("Generate session URL - requires Stripe SDK integration");
                Ok("https://billing.stripe.com/placeholder".to_string())
            }
        )
    }

    pub fn generate_receipt_url() -> FnWrapper<ReceiptInput, impl std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send> {
        create_fn(
            |input: &ReceiptInput| -> Result<ReceiptInput, Box<dyn std::error::Error + Send + Sync>> {
                input.validate()?;
                Ok(input.clone())
            },
            |input: ReceiptInput| async move {
                // Simplified - requires Stripe charges API integration
                println!("Generate receipt URL - requires Stripe SDK integration");
                Ok("https://receipts.stripe.com/placeholder".to_string())
            }
        )
    }
}

#[derive(Debug, Clone, Queryable)]
pub struct BillingInfo {
    pub customer_id: Option<String>,
    pub payment_method_id: Option<String>,
    pub payment_method_type: Option<String>,
    pub payment_method_last4: Option<String>,
    pub balance: i64,
    pub reload: Option<bool>,
    pub reload_amount: Option<i64>,
    pub reload_trigger: Option<i64>,
    pub monthly_limit: Option<i64>,
    pub monthly_usage: Option<i64>,
    pub time_monthly_usage_updated: Option<chrono::NaiveDateTime>,
    pub reload_error: Option<String>,
    pub time_reload_error: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Queryable)]
pub struct PaymentRecord {
    pub workspace_id: String,
    pub id: String,
    pub amount: i64,
    pub invoice_id: Option<String>,
    pub payment_id: Option<String>,
    pub customer_id: Option<String>,
    pub time_created: chrono::NaiveDateTime,
}

#[derive(Debug, Clone, Queryable)]
pub struct UsageRecord {
    pub workspace_id: String,
    pub id: String,
    pub amount: i64,
    pub description: String,
    pub time_created: chrono::NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CheckoutInput {
    pub success_url: String,
    pub cancel_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct SessionInput {
    pub return_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ReceiptInput {
    pub payment_id: String,
}
