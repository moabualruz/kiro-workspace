use std::path::Path;
use serde::{Deserialize, Serialize};
use crate::tool::tool::*;
use crate::skill::Skill;
use crate::agent::agent::Agent;
use crate::permission::Permission;
use crate::util::wildcard::Wildcard;
use crate::config::markdown::ConfigMarkdown;

#[derive(Deserialize, Serialize)]
pub struct Parameters {
    pub name: String,
}

pub struct SkillTool;

impl ToolInfo for SkillTool {
    type Parameters = Parameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "skill"
    }

    async fn init(&self, ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let skills = Skill::all().await?;

        // Filter skills by agent permissions if agent provided
        let accessible_skills = if let Some(ctx) = ctx {
            if let Some(agent) = &ctx.agent {
                let permissions = &agent.permission.skill;
                skills.into_iter().filter(|skill| {
                    let action = Wildcard::all(&skill.name, permissions);
                    action != "deny"
                }).collect::<Vec<_>>()
            } else {
                skills
            }
        } else {
            skills
        };

        let description = {
            let mut parts = vec![
                "Load a skill to get detailed instructions for a specific task.".to_string(),
                "Skills provide specialized knowledge and step-by-step guidance.".to_string(),
                "Use this when a task matches an available skill's description.".to_string(),
                "<available_skills>".to_string(),
            ];

            for skill in &accessible_skills {
                parts.push("  <skill>".to_string());
                parts.push(format!("    <name>{}</name>", skill.name));
                parts.push(format!("    <description>{}</description>", skill.description));
                parts.push("  </skill>".to_string());
            }

            parts.push("</available_skills>".to_string());
            parts.join(" ")
        };

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "name": {
                    "type": "string",
                    "description": "The skill identifier from available_skills (e.g., 'code-review')"
                }
            },
            "required": ["name"]
        });

        let execute = Box::new(|params: Parameters, ctx: Context<Self::MetadataType>| {
            Box::pin(async move {
                let agent = Agent::get(&ctx.agent).await?;

                let skill = Skill::get(&params.name).await?;

                let skill = if let Some(skill) = skill {
                    skill
                } else {
                    let available = Skill::all().await?.into_iter().map(|s| s.name).collect::<Vec<_>>().join(", ");
                    return Err(format!("Skill \"{}\" not found. Available skills: {}", params.name, available).into());
                };

                // Check permission using Wildcard.all on the skill name
                let permissions = &agent.permission.skill;
                let action = Wildcard::all(&params.name, permissions);

                if action == "deny" {
                    return Err(Permission::RejectedError::new(
                        ctx.session_id,
                        "skill".to_string(),
                        ctx.call_id,
                        serde_json::json!({ "skill": params.name }),
                        format!("Access to skill \"{}\" is denied for agent \"{}\".", params.name, agent.name),
                    ).into());
                }

                if action == "ask" {
                    Permission::ask(serde_json::json!({
                        "type": "skill",
                        "pattern": params.name,
                        "sessionID": ctx.session_id,
                        "messageID": ctx.message_id,
                        "callID": ctx.call_id,
                        "title": format!("Load skill: {}", skill.name),
                        "metadata": {
                            "name": skill.name,
                            "description": skill.description
                        }
                    })).await?;
                }

                // Load and parse skill content
                let parsed = ConfigMarkdown::parse(&skill.location).await?;
                let dir = Path::new(&skill.location).parent().unwrap_or(Path::new("")).to_string_lossy();

                // Format output similar to plugin pattern
                let output = vec![
                    format!("## Skill: {}", skill.name),
                    "".to_string(),
                    format!("**Base directory**: {}", dir),
                    "".to_string(),
                    parsed.content.trim().to_string(),
                ].join("\n");

                Ok(ToolResult {
                    title: format!("Loaded skill: {}", skill.name),
                    output,
                    metadata: serde_json::json!({
                        "name": skill.name,
                        "dir": dir
                    }),
                    attachments: None,
                })
            }) as Pin<Box<dyn Future<Output = _> + Send>>
        });

        Ok(ToolDefinition {
            description,
            parameters: parameters_schema,
            execute,
            format_validation_error: None,
        })
    }
}
