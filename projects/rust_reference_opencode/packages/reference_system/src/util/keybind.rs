use serde::{Deserialize, Serialize};

pub mod keybind {
    use super::*;

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    pub struct Info {
        pub name: Option<String>,
        pub ctrl: bool,
        pub meta: bool,
        pub shift: bool,
        pub super_key: bool,
        pub leader: bool,
    }

    pub fn matches(a: &Info, b: &Info) -> bool {
        // Normalize super field (false is equivalent to false)
        let normalized_a = Info {
            super_key: a.super_key,
            ..a.clone()
        };
        let normalized_b = Info {
            super_key: b.super_key,
            ..b.clone()
        };

        normalized_a == normalized_b
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ParsedKey {
        pub name: Option<String>,
        pub ctrl: bool,
        pub meta: bool,
        pub shift: bool,
        pub super_key: Option<bool>,
    }

    pub fn from_parsed_key(key: ParsedKey, leader: bool) -> Info {
        Info {
            name: key.name,
            ctrl: key.ctrl,
            meta: key.meta,
            shift: key.shift,
            super_key: key.super_key.unwrap_or(false),
            leader,
        }
    }

    pub fn to_string(info: &Info) -> String {
        let mut parts = Vec::new();

        if info.ctrl {
            parts.push("ctrl".to_string());
        }
        if info.meta {
            parts.push("alt".to_string());
        }
        if info.super_key {
            parts.push("super".to_string());
        }
        if info.shift {
            parts.push("shift".to_string());
        }
        if let Some(name) = &info.name {
            let display_name = if name == "delete" {
                "del".to_string()
            } else {
                name.clone()
            };
            parts.push(display_name);
        }

        let result = parts.join("+");

        if info.leader {
            if result.is_empty() {
                "<leader>".to_string()
            } else {
                format!("<leader> {}", result)
            }
        } else {
            result
        }
    }

    pub fn parse(key: &str) -> Vec<Info> {
        if key == "none" {
            return vec![];
        }

        key.split(',')
            .map(|combo| {
                // Handle <leader> syntax by replacing with leader+
                let normalized = combo.replace("<leader>", "leader+");
                let parts: Vec<&str> = normalized.to_lowercase().split('+').collect();

                let mut info = Info {
                    ctrl: false,
                    meta: false,
                    shift: false,
                    super_key: false,
                    leader: false,
                    name: None,
                };

                for part in parts {
                    match part {
                        "ctrl" => info.ctrl = true,
                        "alt" | "meta" | "option" => info.meta = true,
                        "super" => info.super_key = true,
                        "shift" => info.shift = true,
                        "leader" => info.leader = true,
                        "esc" => info.name = Some("escape".to_string()),
                        other => info.name = Some(other.to_string()),
                    }
                }

                info
            })
            .collect()
    }
    }

    return result
  }

  export function parse(key: string): Info[] {
    if (key === "none") return []

    return key.split(",").map((combo) => {
      // Handle <leader> syntax by replacing with leader+
      const normalized = combo.replace(/<leader>/g, "leader+")
      const parts = normalized.toLowerCase().split("+")
      const info: Info = {
        ctrl: false,
        meta: false,
        shift: false,
        leader: false,
        name: "",
      }

      for (const part of parts) {
        switch (part) {
          case "ctrl":
            info.ctrl = true
            break
          case "alt":
          case "meta":
          case "option":
            info.meta = true
            break
          case "super":
            info.super = true
            break
          case "shift":
            info.shift = true
            break
          case "leader":
            info.leader = true
            break
          case "esc":
            info.name = "escape"
            break
          default:
            info.name = part
            break
        }
      }

      return info
    })
  }
}
