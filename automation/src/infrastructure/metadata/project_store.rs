//! Project metadata store implementation
//!
//! Provides project-specific metadata operations including CRUD operations,
//! inheritance for grouped projects, and metadata normalization.

use crate::infrastructure::metadata::error::{MetadataError, MetadataResult};
use crate::infrastructure::metadata::store::MetadataStore;
use crate::infrastructure::metadata::versioning::VersionedMetadata;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

