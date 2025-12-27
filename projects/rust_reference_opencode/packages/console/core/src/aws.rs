use serde::{Deserialize, Serialize};
use validator::Validate;
use aws_sdk_sesv2::Client as SesClient;
use crate::console_resource::Resource;
use crate::console_core::util::fn::{create_fn, FnWrapper};

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct SendEmailInput {
    pub to: String,
    pub subject: String,
    pub body: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
}

pub struct AWS {
    ses_client: Option<SesClient>,
}

impl AWS {
    pub fn new() -> Self {
        Self { ses_client: None }
    }

    async fn get_client(&mut self) -> Result<&SesClient, Box<dyn std::error::Error + Send + Sync>> {
        if self.ses_client.is_none() {
            let access_key = Resource::get_string("AWS_SES_ACCESS_KEY_ID")?;
            let secret_key = Resource::get_string("AWS_SES_SECRET_ACCESS_KEY")?;

            let config = aws_config::from_env()
                .region(aws_sdk_sesv2::config::Region::new("us-east-1"))
                .credentials_provider(
                    aws_sdk_sesv2::config::Credentials::new(
                        access_key,
                        secret_key,
                        None,
                        None,
                        "opencode",
                    )
                )
                .load()
                .await;

            let client = SesClient::new(&config);
            self.ses_client = Some(client);
        }

        Ok(self.ses_client.as_ref().unwrap())
    }

    pub fn send_email() -> FnWrapper<SendEmailInput, impl std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send> {
        create_fn(
            |input: &SendEmailInput| -> Result<SendEmailInput, Box<dyn std::error::Error + Send + Sync>> {
                input.validate()?;
                Ok(input.clone())
            },
            |input: SendEmailInput| async move {
                let mut aws = AWS::new();
                let client = aws.get_client().await?;

                let mut destination = aws_sdk_sesv2::types::Destination::builder()
                    .to_addresses(input.to)
                    .build();

                let mut email_content = aws_sdk_sesv2::types::EmailContent::builder()
                    .simple(
                        aws_sdk_sesv2::types::Message::builder()
                            .subject(
                                aws_sdk_sesv2::types::Content::builder()
                                    .charset("UTF-8")
                                    .data(input.subject)
                                    .build()?
                            )
                            .body(
                                aws_sdk_sesv2::types::Body::builder()
                                    .text(
                                        aws_sdk_sesv2::types::Content::builder()
                                            .charset("UTF-8")
                                            .data(input.body.clone())
                                            .build()?
                                    )
                                    .html(
                                        aws_sdk_sesv2::types::Content::builder()
                                            .charset("UTF-8")
                                            .data(input.body)
                                            .build()?
                                    )
                                    .build()
                            )
                            .build()
                    )
                    .build();

                let mut request = client
                    .send_email()
                    .from_email_address("OpenCode Zen <contact@anoma.ly>")
                    .destination(destination);

                if let Some(reply_to) = input.reply_to {
                    request = request.reply_to_addresses(reply_to);
                }

                let result = request.send().await?;

                Ok(())
            }
        )
    }
}
