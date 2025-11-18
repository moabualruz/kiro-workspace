use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use super::types::{NamingConventions, FolderStructures, CodingStandards, TemplateConventions};

/// Thread-safe cache for standards
pub struct StandardsCache {
    naming_conventions: Arc<RwLock<HashMap<String, NamingConventions>>>,
    folder_structures: Arc<RwLock<HashMap<String, FolderStructures>>>,
    coding_standards: Arc<RwLock<HashMap<String, CodingStandards>>>,
    template_conventions: Arc<RwLock<Option<TemplateConventions>>>,
}

impl StandardsCache {
    pub fn new() -> Self {
        Self {
            naming_conventions: Arc::new(RwLock::new(HashMap::new())),
            folder_structures: Arc::new(RwLock::new(HashMap::new())),
            coding_standards: Arc::new(RwLock::new(HashMap::new())),
            template_conventions: Arc::new(RwLock::new(None)),
        }
    }

    /// Get naming conventions for a language
    pub fn get_naming(&self, language: &str) -> Option<NamingConventions> {
        self.naming_conventions
            .read()
            .ok()?
            .get(language)
            .cloned()
    }

    /// Set naming conventions for a language
    pub fn set_naming(&self, language: String, conventions: NamingConventions) {
        if let Ok(mut cache) = self.naming_conventions.write() {
            cache.insert(language, conventions);
        }
    }

    /// Get folder structures for a language
    pub fn get_folders(&self, language: &str) -> Option<FolderStructures> {
        self.folder_structures
            .read()
            .ok()?
            .get(language)
            .cloned()
    }

    /// Set folder structures for a language
    pub fn set_folders(&self, language: String, structures: FolderStructures) {
        if let Ok(mut cache) = self.folder_structures.write() {
            cache.insert(language, structures);
        }
    }

    /// Get coding standards for a language
    pub fn get_standards(&self, language: &str) -> Option<CodingStandards> {
        self.coding_standards
            .read()
            .ok()?
            .get(language)
            .cloned()
    }

    /// Set coding standards for a language
    pub fn set_standards(&self, language: String, standards: CodingStandards) {
        if let Ok(mut cache) = self.coding_standards.write() {
            cache.insert(language, standards);
        }
    }

    /// Get template conventions
    pub fn get_template_conventions(&self) -> Option<TemplateConventions> {
        self.template_conventions.read().ok()?.clone()
    }

    /// Set template conventions
    pub fn set_template_conventions(&self, conventions: TemplateConventions) {
        if let Ok(mut cache) = self.template_conventions.write() {
            *cache = Some(conventions);
        }
    }

    /// Clear all caches
    pub fn clear(&self) {
        if let Ok(mut cache) = self.naming_conventions.write() {
            cache.clear();
        }
        if let Ok(mut cache) = self.folder_structures.write() {
            cache.clear();
        }
        if let Ok(mut cache) = self.coding_standards.write() {
            cache.clear();
        }
        if let Ok(mut cache) = self.template_conventions.write() {
            *cache = None;
        }
    }

    /// Check if cache is empty
    pub fn is_empty(&self) -> bool {
        let naming_empty = self
            .naming_conventions
            .read()
            .map(|c| c.is_empty())
            .unwrap_or(true);
        let folders_empty = self
            .folder_structures
            .read()
            .map(|c| c.is_empty())
            .unwrap_or(true);
        let standards_empty = self
            .coding_standards
            .read()
            .map(|c| c.is_empty())
            .unwrap_or(true);
        let templates_empty = self
            .template_conventions
            .read()
            .map(|c| c.is_none())
            .unwrap_or(true);

        naming_empty && folders_empty && standards_empty && templates_empty
    }
}

impl Default for StandardsCache {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for StandardsCache {
    fn clone(&self) -> Self {
        Self {
            naming_conventions: Arc::clone(&self.naming_conventions),
            folder_structures: Arc::clone(&self.folder_structures),
            coding_standards: Arc::clone(&self.coding_standards),
            template_conventions: Arc::clone(&self.template_conventions),
        }
    }
}
