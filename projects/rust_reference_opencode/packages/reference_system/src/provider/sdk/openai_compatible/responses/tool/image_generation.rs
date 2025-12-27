// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/tool/image-generation.ts
// Image generation tool types

use serde::{Deserialize, Serialize};

/// Image generation output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageGenerationOutput {
    pub result: String,
}
