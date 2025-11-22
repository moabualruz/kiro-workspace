//! # Deprecated Code Module
//!
//! This module contains code that has been deprecated and is scheduled for removal.
//! Users should migrate to the recommended alternatives as documented in the
//! deprecation notices and migration guides.
//!
//! ## Purpose
//!
//! The deprecated module serves several important purposes:
//!
//! 1. **Backward Compatibility**: Maintains support for legacy code during transition period
//! 2. **Clear Deprecation Path**: Provides explicit migration guidance
//! 3. **Organized Removal**: Isolates deprecated code for easier cleanup
//! 4. **Documentation**: Centralizes deprecation information
//!
//! ## Deprecation Timeline
//!
//! - **Current Status**: Deprecated items are isolated in this module
//! - **Migration Period**: 6 months from deprecation announcement
//! - **Removal**: Items will be removed in the next major version
//! - **Support**: Deprecated items receive bug fixes but no new features
//!
//! ## Migration Guide
//!
//! For detailed migration instructions, see `DEPRECATION.md` in this directory.
//!
//! ## Deprecation Rationale
//!
//! Items are deprecated when:
//!
//! - **Better Alternatives Exist**: A superior approach or library is available
//! - **Design Changes**: System architecture has evolved
//! - **Performance Issues**: Legacy code has performance problems
//! - **Maintenance Burden**: Code is difficult to maintain or extend
//! - **API Improvements**: New API design is cleaner or more intuitive
//!
//! ## Using Deprecated Code
//!
//! While deprecated code is still available, using it will generate compiler warnings:
//!
//! ```ignore
//! #[deprecated(since = "0.1.0", note = "Use new_function instead")]
//! pub fn old_function() {
//!     // Implementation
//! }
//! ```
//!
//! To suppress deprecation warnings temporarily:
//!
//! ```ignore
//! #[allow(deprecated)]
//! fn use_deprecated_code() {
//!     old_function(); // No warning
//! }
//! ```
//!
//! ## Migration Examples
//!
//! ### Example 1: Function Migration
//!
//! **Old (Deprecated)**:
//! ```ignore
//! use workspace_tools::deprecated::old_api::create_project;
//!
//! let project = create_project("my-project")?;
//! ```
//!
//! **New (Recommended)**:
//! ```ignore
//! use workspace_tools::core::project::Project;
//!
//! let project = Project::new("my-project")?;
//! ```
//!
//! ### Example 2: Module Migration
//!
//! **Old (Deprecated)**:
//! ```ignore
//! use workspace_tools::deprecated::modules::old_module;
//!
//! old_module::do_something()?;
//! ```
//!
//! **New (Recommended)**:
//! ```ignore
//! use workspace_tools::infrastructure::new_service;
//!
//! new_service::do_something()?;
//! ```
//!
//! ## Submodules
//!
//! - [`modules`] - Deprecated module implementations
//!
//! ## Deprecation Checklist
//!
//! When deprecating code, ensure:
//!
//! - [ ] Add `#[deprecated]` attribute with clear message
//! - [ ] Document migration path in deprecation message
//! - [ ] Update `DEPRECATION.md` with detailed guide
//! - [ ] Provide code examples for migration
//! - [ ] Update related documentation
//! - [ ] Add migration tests if applicable
//! - [ ] Announce deprecation in release notes
//! - [ ] Set removal timeline (typically 6 months)
//!
//! ## Removal Process
//!
//! When removing deprecated code:
//!
//! 1. **Verify Migration**: Ensure users have migrated to alternatives
//! 2. **Final Warning**: Include deprecation notice in final release
//! 3. **Remove Code**: Delete deprecated code in next major version
//! 4. **Update Documentation**: Remove references to deprecated code
//! 5. **Announce Removal**: Document removal in release notes
//!
//! ## Related Documentation
//!
//! - `DEPRECATION.md` - Detailed deprecation and migration guide
//! - `src/deprecated/DEPRECATION.md` - Specific deprecation information
//! - Release notes - Deprecation announcements and timelines

pub mod modules;
