use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use validator::Validate;
use crate::console_core::{account::Account, workspace::Workspace, actor::Actor, user::User, database::Database};
use crate::console_core::schema::{workspace::WorkspaceTable, user::UserTable, auth::AuthTable};
use crate::console_core::identifier::Identifier;
use crate::console_resource::Resource;
use diesel::prelude::*;
use oauth2::{basic::BasicClient, AuthUrl, ClientId, ClientSecret, RedirectUrl, TokenUrl};
use oauth2::reqwest::async_http_client;
use reqwest::Client;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AccountSubject {
    pub account_id: String,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UserSubject {
    pub user_id: String,
    pub workspace_id: String,
}

#[derive(Debug, Clone)]
pub struct AuthSubjects;

impl AuthSubjects {
    pub fn account(account_id: String, email: String) -> AccountSubject {
        AccountSubject { account_id, email }
    }

    pub fn user(user_id: String, workspace_id: String) -> UserSubject {
        UserSubject { user_id, workspace_id }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthTheme {
    pub logo: String,
    // Other theme fields would go here
}

impl Default for AuthTheme {
    fn default() -> Self {
        Self {
            logo: "https://opencode.ai/favicon.svg".to_string(),
        }
    }
}

#[derive(Debug)]
pub struct AuthHandler {
    github_client: BasicClient,
    google_client: BasicClient,
    http_client: Client,
    theme: AuthTheme,
}

impl AuthHandler {
    pub fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let github_client = BasicClient::new(
            ClientId::new(Resource::get_string("GITHUB_CLIENT_ID_CONSOLE")?),
            Some(ClientSecret::new(Resource::get_string("GITHUB_CLIENT_SECRET_CONSOLE")?)),
            AuthUrl::new("https://github.com/login/oauth/authorize".to_string())?,
            Some(TokenUrl::new("https://github.com/login/oauth/access_token".to_string())?),
        )
        .set_redirect_uri(RedirectUrl::new("http://localhost:3000/auth/github/callback".to_string())?);

        let google_client = BasicClient::new(
            ClientId::new(Resource::get_string("GOOGLE_CLIENT_ID")?),
            Some(ClientSecret::new("".to_string())), // Google doesn't use client secret in the same way
            AuthUrl::new("https://accounts.google.com/o/oauth2/auth".to_string())?,
            Some(TokenUrl::new("https://oauth2.googleapis.com/token".to_string())?),
        )
        .set_redirect_uri(RedirectUrl::new("http://localhost:3000/auth/google/callback".to_string())?);

        Ok(Self {
            github_client,
            google_client,
            http_client: Client::new(),
            theme: AuthTheme::default(),
        })
    }

    pub async fn handle_request(&self, request: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Simplified OAuth handling - this would need much more implementation
        // for a full OAuth flow with GitHub/Google providers

        // For now, return a placeholder response
        Ok("Auth endpoint - full implementation needed".to_string())
    }

    pub async fn handle_github_callback(&self, code: &str) -> Result<AccountSubject, Box<dyn std::error::Error + Send + Sync>> {
        // Exchange code for token
        let token_result = self.github_client
            .exchange_code(oauth2::AuthorizationCode::new(code.to_string()))
            .request_async(async_http_client)
            .await?;

        let access_token = token_result.access_token().secret();

        // Get user info from GitHub
        let user_response = self.http_client
            .get("https://api.github.com/user")
            .header("Authorization", format!("Bearer {}", access_token))
            .header("User-Agent", "opencode")
            .send()
            .await?;

        let user: serde_json::Value = user_response.json().await?;

        // Get user emails
        let emails_response = self.http_client
            .get("https://api.github.com/user/emails")
            .header("Authorization", format!("Bearer {}", access_token))
            .header("User-Agent", "opencode")
            .send()
            .await?;

        let emails: Vec<serde_json::Value> = emails_response.json().await?;
        let primary_email = emails
            .iter()
            .find(|email| email["primary"].as_bool().unwrap_or(false) &&
                         email["verified"].as_bool().unwrap_or(false))
            .and_then(|email| email["email"].as_str())
            .ok_or("No verified primary email found")?;

        let subject = user["id"].as_u64().ok_or("No user ID")?.to_string();

        // Check if account exists, create if not
        let account_id = self.find_or_create_account("github", &subject, primary_email).await?;

        Ok(AuthSubjects::account(account_id, primary_email.to_string()))
    }

    pub async fn handle_google_callback(&self, code: &str) -> Result<AccountSubject, Box<dyn std::error::Error + Send + Sync>> {
        // Exchange code for token
        let token_result = self.google_client
            .exchange_code(oauth2::AuthorizationCode::new(code.to_string()))
            .request_async(async_http_client)
            .await?;

        let id_token = token_result.id_token().ok_or("No ID token")?;
        let claims = id_token.payload();

        let email_verified = claims.get("email_verified")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        if !email_verified {
            return Err("Google email not verified".into());
        }

        let subject = claims.get("sub")
            .and_then(|v| v.as_str())
            .ok_or("No subject in ID token")?;

        let email = claims.get("email")
            .and_then(|v| v.as_str())
            .ok_or("No email in ID token")?;

        // Check if account exists, create if not
        let account_id = self.find_or_create_account("google", subject, email).await?;

        Ok(AuthSubjects::account(account_id, email.to_string()))
    }

    async fn find_or_create_account(&self, provider: &str, subject: &str, email: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Check existing auth records
        let existing_auth = Database::use_db(|conn| {
            AuthTable::table
                .filter(AuthTable::provider.eq(provider))
                .filter(AuthTable::subject.eq(subject))
                .first::<AuthRecord>(conn)
                .optional()
        }).await?;

        if let Some(auth) = existing_auth {
            return Ok(auth.account_id);
        }

        // Check by email
        let email_auth = Database::use_db(|conn| {
            AuthTable::table
                .filter(AuthTable::provider.eq("email"))
                .filter(AuthTable::subject.eq(email))
                .first::<AuthRecord>(conn)
                .optional()
        }).await?;

        let account_id = if let Some(auth) = email_auth {
            auth.account_id
        } else {
            // Create new account
            Account::create().await?
        };

        // Create auth records
        let auth_records = vec![
            AuthRecord {
                id: Identifier::create(false, None),
                account_id: account_id.clone(),
                provider: provider.to_string(),
                subject: subject.to_string(),
                time_deleted: None,
            },
            AuthRecord {
                id: Identifier::create(false, None),
                account_id: account_id.clone(),
                provider: "email".to_string(),
                subject: email.to_string(),
                time_deleted: None,
            },
        ];

        Database::use_db(|conn| {
            diesel::insert_into(AuthTable::table)
                .values(&auth_records)
                .execute(conn)
        }).await?;

        // Ensure user has a workspace
        self.ensure_user_workspace(&account_id, email).await?;

        Ok(account_id)
    }

    async fn ensure_user_workspace(&self, account_id: &str, email: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Actor::provide("account", account_id, email, || async {
            User::join_invited_workspaces().await?;

            let workspaces = Database::use_db(|conn| {
                WorkspaceTable::table
                    .inner_join(UserTable::table.on(UserTable::workspace_id.eq(WorkspaceTable::id)))
                    .filter(UserTable::account_id.eq(account_id))
                    .filter(UserTable::time_deleted.is_null())
                    .filter(WorkspaceTable::time_deleted.is_null())
                    .select(WorkspaceTable::id)
                    .load::<String>(conn)
            }).await?;

            if workspaces.is_empty() {
                Workspace::create("Default").await?;
            }

            Ok(())
        }).await
    }
}

// Database record structures
#[derive(Queryable, Insertable, Debug)]
#[table_name = "auth"]
pub struct AuthRecord {
    pub id: String,
    pub account_id: String,
    pub provider: String,
    pub subject: String,
    pub time_deleted: Option<chrono::NaiveDateTime>,
}
    const result = await issuer({
      theme: MY_THEME,
      providers: {
        github: GithubProvider({
          clientID: Resource.GITHUB_CLIENT_ID_CONSOLE.value,
          clientSecret: Resource.GITHUB_CLIENT_SECRET_CONSOLE.value,
          scopes: ["read:user", "user:email"],
        }),
        google: GoogleOidcProvider({
          clientID: Resource.GOOGLE_CLIENT_ID.value,
          scopes: ["openid", "email"],
        }),
        //        email: CodeProvider({
        //          async request(req, state, form, error) {
        //            console.log(state)
        //            const params = new URLSearchParams()
        //            if (error) {
        //              params.set("error", error.type)
        //            }
        //            if (state.type === "start") {
        //              return Response.redirect(process.env.AUTH_FRONTEND_URL + "/auth/email?" + params.toString(), 302)
        //            }
        //
        //            if (state.type === "code") {
        //              return Response.redirect(process.env.AUTH_FRONTEND_URL + "/auth/code?" + params.toString(), 302)
        //            }
        //
        //            return new Response("ok")
        //          },
        //          async sendCode(claims, code) {
        //            const email = z.string().email().parse(claims.email)
        //            const cmd = new SendEmailCommand({
        //              Destination: {
        //                ToAddresses: [email],
        //              },
        //              FromEmailAddress: `SST <auth@${Resource.Email.sender}>`,
        //              Content: {
        //                Simple: {
        //                  Body: {
        //                    Html: {
        //                      Data: `Your pin code is <strong>${code}</strong>`,
        //                    },
        //                    Text: {
        //                      Data: `Your pin code is ${code}`,
        //                    },
        //                  },
        //                  Subject: {
        //                    Data: "SST Console Pin Code: " + code,
        //                  },
        //                },
        //              },
        //            })
        //            await ses.send(cmd)
        //          },
        //        }),
      },
      storage: CloudflareStorage({
        // @ts-ignore
        namespace: env.AuthStorage,
      }),
      subjects,
      async success(ctx, response) {
        console.log(response)

        let subject: string | undefined
        let email: string | undefined

        if (response.provider === "github") {
          const emails = (await fetch("https://api.github.com/user/emails", {
            headers: {
              Authorization: `Bearer ${response.tokenset.access}`,
              "User-Agent": "opencode",
              Accept: "application/vnd.github+json",
            },
          }).then((x) => x.json())) as any
          const user = (await fetch("https://api.github.com/user", {
            headers: {
              Authorization: `Bearer ${response.tokenset.access}`,
              "User-Agent": "opencode",
              Accept: "application/vnd.github+json",
            },
          }).then((x) => x.json())) as any
          subject = user.id.toString()
          email = emails.find((x: any) => x.primary && x.verified)?.email
        } else if (response.provider === "google") {
          if (!response.id.email_verified) throw new Error("Google email not verified")
          subject = response.id.sub as string
          email = response.id.email as string
        } else throw new Error("Unsupported provider")

        if (!email) throw new Error("No email found")
        if (!subject) throw new Error("No subject found")

        if (Resource.App.stage !== "production" && !email.endsWith("@anoma.ly")) {
          throw new Error("Invalid email")
        }

        // Get account
        const accountID = await (async () => {
          const matches = await Database.use(async (tx) =>
            tx
              .select({
                provider: AuthTable.provider,
                accountID: AuthTable.accountID,
              })
              .from(AuthTable)
              .where(
                or(
                  and(eq(AuthTable.provider, response.provider), eq(AuthTable.subject, subject)),
                  and(eq(AuthTable.provider, "email"), eq(AuthTable.subject, email)),
                ),
              ),
          )
          const idByProvider = matches.find((x) => x.provider === response.provider)?.accountID
          const idByEmail = matches.find((x) => x.provider === "email")?.accountID
          if (idByProvider && idByEmail) return idByProvider

          // create account if not found
          let accountID = idByProvider ?? idByEmail
          if (!accountID) {
            console.log("creating account for", email)
            accountID = await Account.create({})
          }

          await Database.use(async (tx) =>
            tx
              .insert(AuthTable)
              .values([
                {
                  id: Identifier.create("auth"),
                  accountID,
                  provider: response.provider,
                  subject,
                },
                {
                  id: Identifier.create("auth"),
                  accountID,
                  provider: "email",
                  subject: email,
                },
              ])
              .onDuplicateKeyUpdate({
                set: {
                  timeDeleted: null,
                },
              }),
          )

          return accountID
        })()

        // Get workspace
        await Actor.provide("account", { accountID, email }, async () => {
          await User.joinInvitedWorkspaces()
          const workspaces = await Database.use((tx) =>
            tx
              .select({ id: WorkspaceTable.id })
              .from(WorkspaceTable)
              .innerJoin(UserTable, eq(UserTable.workspaceID, WorkspaceTable.id))
              .where(
                and(
                  eq(UserTable.accountID, accountID),
                  isNull(UserTable.timeDeleted),
                  isNull(WorkspaceTable.timeDeleted),
                ),
              ),
          )
          if (workspaces.length === 0) {
            await Workspace.create({ name: "Default" })
          }
        })
        return ctx.subject("account", accountID, { accountID, email })
      },
    }).fetch(request, env, ctx)
    return result
  },
}
