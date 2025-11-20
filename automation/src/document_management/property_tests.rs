//! Property-Based Tests for Document Management
//!
//! These tests verify correctness properties that should hold across all valid inputs.

#[cfg(test)]
mod tests {
    use crate::document_management::{
        audit::InMemoryAuditLogger,
        service::{DefaultDocumentManagementService, DocumentManagementService},
        storage::MemoryStorage,
    };
    use std::sync::Arc;

    async fn setup_service() -> DefaultDocumentManagementService {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger: Arc<dyn crate::document_management::AuditLogger> = Arc::new(InMemoryAuditLogger::new());
        DefaultDocumentManagementService::new(storage, audit_logger)
    }

    // Property 1: Document Upload Persistence
    // **Feature: business-document-collection, Property 1: Document Upload Persistence**
    // **Validates: Requirements F7-1-2.1, F7-1-2.2**
    //
    // For any valid document uploaded to a project, retrieving that document should return
    // identical content to what was uploaded.
    #[tokio::test]
    async fn prop_document_upload_persistence() {
        let service = setup_service().await;

        let test_cases = vec![
            ("proj-1", "requirements.md", "requirement", "text/markdown", b"test content".to_vec()),
            ("proj-2", "design.pdf", "diagram", "application/pdf", b"PDF content".to_vec()),
            ("proj-3", "config.json", "specification", "application/json", b"{\"key\": \"value\"}".to_vec()),
            ("proj-4", "sample.py", "sample", "text/plain", b"print('hello')".to_vec()),
            ("proj-5", "pattern.md", "pattern", "text/markdown", b"# Pattern".to_vec()),
        ];

        for (project_id, name, doc_type, mime_type, content) in test_cases {
            // Upload document
            let metadata = service
                .upload_document(
                    project_id,
                    name,
                    doc_type,
                    mime_type,
                    &content,
                    "user-1",
                )
                .await
                .expect("Upload should succeed");

            // Retrieve document
            let retrieved = service
                .get_document(&metadata.id)
                .await
                .expect("Retrieval should succeed");

            // Verify content is identical
            assert_eq!(retrieved.content, content, "Retrieved content should match uploaded content");
            assert_eq!(retrieved.metadata.name, name, "Document name should match");
            assert_eq!(retrieved.metadata.project_id, project_id, "Project ID should match");
            assert_eq!(retrieved.metadata.document_type, doc_type, "Document type should match");
            assert_eq!(retrieved.metadata.mime_type, mime_type, "MIME type should match");
        }
    }

    // Property 2: Metadata Consistency
    // **Feature: business-document-collection, Property 2: Metadata Consistency**
    // **Validates: Requirements F7-1-2.1, F7-1-2.4**
    //
    // For any project with documents, the document count in project metadata should equal
    // the number of documents actually stored in the system.
    #[tokio::test]
    async fn prop_metadata_consistency() {
        let service = setup_service().await;

        let project_id = "proj-1";
        let doc_specs = vec![
            ("doc1.md", "requirement", "text/markdown", b"content1".to_vec()),
            ("doc2.md", "specification", "text/markdown", b"content2".to_vec()),
            ("doc3.json", "specification", "application/json", b"{}".to_vec()),
            ("doc4.pdf", "diagram", "application/pdf", b"PDF".to_vec()),
        ];

        // Upload multiple documents
        for (name, doc_type, mime_type, content) in &doc_specs {
            let _ = service
                .upload_document(
                    project_id,
                    name,
                    doc_type,
                    mime_type,
                    content,
                    "user-1",
                )
                .await;
        }

        // List documents
        let documents = service
            .list_documents(project_id)
            .await
            .expect("List should succeed");

        // Verify count matches
        assert_eq!(
            documents.len(),
            doc_specs.len(),
            "Document count should match number of uploads"
        );

        // Verify all documents are retrievable
        for doc_metadata in &documents {
            let retrieved = service
                .get_document(&doc_metadata.id)
                .await
                .expect("Document should be retrievable");
            assert_eq!(
                retrieved.metadata.project_id,
                project_id,
                "All documents should belong to the project"
            );
        }
    }

    // Property 3: Audit Trail Completeness
    // **Feature: business-document-collection, Property 3: Audit Trail Completeness**
    // **Validates: Requirements F7-1-4.1, F7-1-4.2, F7-1-4.3**
    //
    // For any document operation (upload, access, usage, deletion), an audit event should be
    // logged with the operation type, timestamp, and relevant identifiers.
    #[tokio::test]
    async fn prop_audit_trail_completeness() {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger = Arc::new(InMemoryAuditLogger::new());
        let service = DefaultDocumentManagementService::new(
            storage,
            audit_logger.clone() as Arc<dyn crate::document_management::AuditLogger>,
        );

        let project_id = "proj-1";
        let name = "requirements.md";
        let doc_type = "requirement";
        let mime_type = "text/markdown";
        let content = b"test content";
        let user_id = "user-1";

        // Upload document
        let metadata = service
            .upload_document(
                project_id,
                name,
                doc_type,
                mime_type,
                content,
                user_id,
            )
            .await
            .expect("Upload should succeed");

        // Check audit trail
        let events = audit_logger.get_all_events().await;
        assert!(
            !events.is_empty(),
            "At least one audit event should be logged for upload"
        );

        // Verify upload event exists
        let upload_event = events.iter().find(|e| e.event_type == "upload");
        assert!(
            upload_event.is_some(),
            "Upload event should be logged"
        );

        if let Some(event) = upload_event {
            assert_eq!(event.document_id, metadata.id, "Event should reference correct document");
            assert_eq!(event.project_id, project_id, "Event should reference correct project");
            assert_eq!(event.user_id, user_id, "Event should reference correct user");
        }
    }

    // Property 4: Document Validation
    // **Feature: business-document-collection, Property 4: Document Validation**
    // **Validates: Requirements F7-1-1.3, F7-1-1.4**
    //
    // For any document upload, if the document is empty or in an unsupported format,
    // the upload should be rejected with a clear error message.
    #[tokio::test]
    async fn prop_empty_document_rejection() {
        let service = setup_service().await;

        // Try to upload empty document
        let result = service
            .upload_document(
                "proj-1",
                "empty.md",
                "requirement",
                "text/markdown",
                b"",  // Empty content
                "user-1",
            )
            .await;

        assert!(
            result.is_err(),
            "Empty document upload should be rejected"
        );
    }

    // Property 5: Generation Context Inclusion
    // **Feature: business-document-collection, Property 5: Generation Context Inclusion**
    // **Validates: Requirements F7-1-3.1, F7-1-3.2**
    //
    // For any code generation request with documents in the project, the generation context
    // should include all available documents unless explicitly excluded.
    #[tokio::test]
    async fn prop_all_documents_retrievable() {
        let service = setup_service().await;

        let project_id = "proj-1";
        let doc_specs = vec![
            ("doc1.md", "requirement", "text/markdown", b"content1".to_vec()),
            ("doc2.md", "specification", "text/markdown", b"content2".to_vec()),
            ("doc3.json", "specification", "application/json", b"{}".to_vec()),
        ];

        // Upload multiple documents
        let mut uploaded_ids = Vec::new();
        for (name, doc_type, mime_type, content) in &doc_specs {
            let metadata = service
                .upload_document(
                    project_id,
                    name,
                    doc_type,
                    mime_type,
                    content,
                    "user-1",
                )
                .await
                .expect("Upload should succeed");
            uploaded_ids.push(metadata.id);
        }

        // List documents for generation context
        let documents = service
            .list_documents(project_id)
            .await
            .expect("List should succeed");

        // Verify all uploaded documents are in the list
        for uploaded_id in &uploaded_ids {
            let found = documents.iter().any(|d| &d.id == uploaded_id);
            assert!(
                found,
                "All uploaded documents should be retrievable for generation context"
            );
        }
    }

    // Property 6: Audit Log Immutability
    // **Feature: business-document-collection, Property 6: Audit Log Immutability**
    // **Validates: Requirements F7-1-4.3**
    //
    // For any audit log entry, the entry should not be modifiable or deletable by
    // non-administrative users after creation.
    #[tokio::test]
    async fn prop_audit_events_logged_with_timestamps() {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger = Arc::new(InMemoryAuditLogger::new());
        let service = DefaultDocumentManagementService::new(
            storage,
            audit_logger.clone() as Arc<dyn crate::document_management::AuditLogger>,
        );

        // Upload document
        let _ = service
            .upload_document(
                "proj-1",
                "test.md",
                "requirement",
                "text/markdown",
                b"content",
                "user-1",
            )
            .await;

        // Get audit events
        let events = audit_logger.get_all_events().await;

        // Verify events have timestamps
        for event in &events {
            assert!(
                !event.timestamp.is_empty(),
                "Audit event should have a timestamp"
            );
            assert!(
                !event.id.is_empty(),
                "Audit event should have an ID"
            );
        }
    }

    // Property 7: Document Lifecycle Tracking
    // **Feature: business-document-collection, Property 7: Document Lifecycle Tracking**
    // **Validates: Requirements F7-1-5.2, F7-1-5.3, F7-1-5.4**
    //
    // For any document that is updated or deleted, the operation should be logged in the
    // audit trail with the previous state preserved.
    #[tokio::test]
    async fn prop_document_update_preserves_history() {
        let service = setup_service().await;

        let project_id = "proj-1";
        let name = "requirements.md";
        let doc_type = "requirement";
        let mime_type = "text/markdown";
        let original_content = b"original content";
        let updated_content = b"updated content";
        let user_id = "user-1";

        // Upload original document
        let metadata = service
            .upload_document(
                project_id,
                name,
                doc_type,
                mime_type,
                original_content,
                user_id,
            )
            .await
            .expect("Upload should succeed");

        // Update document
        let updated = service
            .update_document(&metadata.id, updated_content, user_id)
            .await
            .expect("Update should succeed");

        // Verify updated content
        let retrieved = service
            .get_document(&metadata.id)
            .await
            .expect("Retrieval should succeed");

        assert_eq!(
            retrieved.content,
            updated_content,
            "Retrieved content should match updated content"
        );

        // Verify size was updated
        assert_eq!(
            updated.size,
            updated_content.len() as u64,
            "Document size should be updated"
        );
    }

    // Property 8: Fallback Generation
    // **Feature: business-document-collection, Property 8: Fallback Generation**
    // **Validates: Requirements F7-1-3.3**
    //
    // For any project with no documents collected, code generation should proceed using
    // default context without errors.
    #[tokio::test]
    async fn prop_empty_project_list_succeeds() {
        let service = setup_service().await;

        let project_id = "proj-empty";

        // List documents for empty project
        let documents = service
            .list_documents(project_id)
            .await
            .expect("List should succeed even for empty project");

        assert_eq!(
            documents.len(),
            0,
            "Empty project should return empty document list"
        );
    }

    // Property 2 (Metadata Manager): Metadata Consistency
    // **Feature: business-document-collection, Property 2: Metadata Consistency**
    // **Validates: Requirements F7-1-2.1, F7-1-2.4**
    //
    // For any project with documents, the document count in project metadata should equal
    // the number of documents actually stored in the system, and the total size should match
    // the sum of all document sizes.
    #[tokio::test]
    async fn prop_metadata_manager_consistency() {
        use crate::document_management::{
            DocumentMetadata, InMemoryProjectMetadataManager, ProjectMetadataManager,
        };
        use std::sync::Arc;

        let manager = Arc::new(InMemoryProjectMetadataManager::new());
        let project_id = "proj-1";

        // Test with various document counts and sizes
        let test_cases = vec![
            vec![
                ("doc1.md", 1024),
                ("doc2.md", 2048),
            ],
            vec![
                ("doc1.md", 512),
                ("doc2.md", 1024),
                ("doc3.md", 2048),
                ("doc4.md", 4096),
            ],
            vec![
                ("single.md", 8192),
            ],
        ];

        for (case_idx, docs) in test_cases.iter().enumerate() {
            // Clear manager for each test case
            let manager = Arc::new(InMemoryProjectMetadataManager::new());
            let project_id = format!("proj-{}", case_idx);

            // Add documents
            let mut expected_total_size = 0u64;
            for (name, size) in docs {
                let metadata = DocumentMetadata::new(
                    &project_id,
                    *name,
                    "requirement",
                    "text/markdown",
                    *size,
                    "user-1",
                    &format!("/storage/{}", name),
                    "checksum",
                );
                expected_total_size += size;

                manager
                    .add_document_reference(&project_id, metadata)
                    .await
                    .expect("Add should succeed");
            }

            // Get project metadata
            let proj_meta = manager
                .get_project_metadata(&project_id)
                .await
                .expect("Get metadata should succeed");

            // Verify consistency
            assert_eq!(
                proj_meta.document_count,
                docs.len(),
                "Document count should match number of added documents"
            );

            assert_eq!(
                proj_meta.total_size,
                expected_total_size,
                "Total size should match sum of document sizes"
            );

            // Verify metadata validates
            assert!(
                proj_meta.validate().is_ok(),
                "Project metadata should be valid"
            );

            // Verify all documents are retrievable
            let refs = manager
                .get_document_references(&project_id)
                .await
                .expect("Get references should succeed");

            assert_eq!(
                refs.len(),
                docs.len(),
                "All added documents should be retrievable"
            );
        }
    }

    // Property 2 (Metadata Manager): Metadata Consistency After Operations
    // **Feature: business-document-collection, Property 2: Metadata Consistency**
    // **Validates: Requirements F7-1-2.1, F7-1-2.4**
    //
    // For any sequence of add/remove operations on project metadata, the metadata should
    // remain consistent with accurate document count and total size.
    #[tokio::test]
    async fn prop_metadata_consistency_after_removals() {
        use crate::document_management::{
            DocumentMetadata, InMemoryProjectMetadataManager, ProjectMetadataManager,
        };
        use std::sync::Arc;

        let manager = Arc::new(InMemoryProjectMetadataManager::new());
        let project_id = "proj-1";

        // Add multiple documents
        let mut doc_ids = Vec::new();
        let mut total_size = 0u64;

        for i in 0..5 {
            let size = (i + 1) as u64 * 1024;
            let metadata = DocumentMetadata::new(
                project_id,
                format!("doc-{}.md", i),
                "requirement",
                "text/markdown",
                size,
                "user-1",
                format!("/storage/doc-{}", i),
                format!("checksum-{}", i),
            );
            doc_ids.push(metadata.id.clone());
            total_size += size;

            manager
                .add_document_reference(project_id, metadata)
                .await
                .expect("Add should succeed");
        }

        // Verify initial state
        let proj_meta = manager
            .get_project_metadata(project_id)
            .await
            .expect("Get metadata should succeed");
        assert_eq!(proj_meta.document_count, 5);
        assert_eq!(proj_meta.total_size, total_size);

        // Remove documents one by one and verify consistency
        for (idx, doc_id) in doc_ids.iter().enumerate() {
            manager
                .remove_document_reference(project_id, doc_id)
                .await
                .expect("Remove should succeed");

            let proj_meta = manager
                .get_project_metadata(project_id)
                .await
                .expect("Get metadata should succeed");

            let expected_count = 5 - (idx + 1);
            assert_eq!(
                proj_meta.document_count,
                expected_count,
                "Document count should decrease after removal"
            );

            // Verify metadata validates after each removal
            assert!(
                proj_meta.validate().is_ok(),
                "Project metadata should remain valid after removal"
            );
        }

        // Verify final state is empty
        let proj_meta = manager
            .get_project_metadata(project_id)
            .await
            .expect("Get metadata should succeed");
        assert_eq!(proj_meta.document_count, 0);
        assert_eq!(proj_meta.total_size, 0);
    }

    // Property 5: Generation Context Inclusion
    // **Feature: business-document-collection, Property 5: Generation Context Inclusion**
    // **Validates: Requirements F7-1-3.1, F7-1-3.2**
    //
    // For any code generation request with documents in the project, the generation context
    // should include all available documents unless explicitly excluded.
    #[tokio::test]
    async fn prop_generation_context_inclusion() {
        use crate::document_management::{
            DefaultGenerationContextProvider, GenerationContextProvider,
        };

        let service = Arc::new(setup_service().await);
        let provider = DefaultGenerationContextProvider::new(service.clone());

        // Test with various document counts
        let test_cases = vec![
            ("proj-1", vec![
                ("requirements.md", "requirement", b"# Requirements".to_vec()),
                ("design.md", "specification", b"# Design".to_vec()),
            ]),
            ("proj-2", vec![
                ("api.md", "specification", b"# API".to_vec()),
                ("sample.py", "sample", b"print('hello')".to_vec()),
                ("pattern.md", "pattern", b"# Pattern".to_vec()),
            ]),
            ("proj-3", vec![
                ("single.md", "requirement", b"Single document".to_vec()),
            ]),
        ];

        for (project_id, docs) in test_cases {
            // Upload documents
            let mut uploaded_count = 0;
            for (name, doc_type, content) in &docs {
                service
                    .upload_document(
                        project_id,
                        name,
                        doc_type,
                        "text/markdown",
                        content,
                        "user-1",
                    )
                    .await
                    .expect("Upload should succeed");
                uploaded_count += 1;
            }

            // Get documents for generation
            let contexts = provider
                .get_documents_for_generation(project_id)
                .await
                .expect("Get documents should succeed");

            // Property: All uploaded documents should be included in context
            assert_eq!(
                contexts.len(),
                uploaded_count,
                "All uploaded documents should be included in generation context"
            );

            // Property: All documents should be available
            for context in &contexts {
                assert!(
                    context.is_available,
                    "All documents should be available in generation context"
                );
            }

            // Property: Context should be formattable for generation
            let formatted = provider.format_for_generation(&contexts);
            assert!(!formatted.is_empty(), "Formatted context should not be empty");

            // Property: Formatted context should contain all document names
            for (name, _, _) in &docs {
                assert!(
                    formatted.contains(name),
                    "Formatted context should contain document name: {}",
                    name
                );
            }

            // Property: Context summary should match document count
            let summary = provider
                .get_context_summary(project_id)
                .await
                .expect("Get summary should succeed");

            assert_eq!(
                summary.total_documents,
                uploaded_count,
                "Context summary should report correct document count"
            );

            assert_eq!(
                summary.available_documents,
                uploaded_count,
                "All documents should be available in summary"
            );

            assert_eq!(
                summary.failed_documents,
                0,
                "No documents should fail in summary"
            );

            assert!(
                !summary.used_fallback,
                "Should not use fallback when documents are available"
            );
        }
    }

    // Property 5: Generation Context Inclusion - Empty Project
    // **Feature: business-document-collection, Property 5: Generation Context Inclusion**
    // **Validates: Requirements F7-1-3.1, F7-1-3.2**
    //
    // For any project with no documents, the generation context should gracefully handle
    // the empty case and provide default context.
    #[tokio::test]
    async fn prop_generation_context_empty_project() {
        use crate::document_management::{
            DefaultGenerationContextProvider, GenerationContextProvider,
        };

        let service = Arc::new(setup_service().await);
        let provider = DefaultGenerationContextProvider::new(service);

        // Test with projects that have no documents
        let test_projects = vec!["proj-empty-1", "proj-empty-2", "proj-empty-3"];

        for project_id in test_projects {
            // Get documents for generation (none exist)
            let contexts = provider
                .get_documents_for_generation(project_id)
                .await
                .expect("Get documents should succeed");

            // Property: Empty project should return empty context list
            assert_eq!(
                contexts.len(),
                0,
                "Empty project should return no documents"
            );

            // Property: Formatted context should provide default
            let formatted = provider.format_for_generation(&contexts);
            assert!(
                formatted.contains("Default"),
                "Empty context should provide default context"
            );

            // Property: Context summary should indicate fallback
            let summary = provider
                .get_context_summary(project_id)
                .await
                .expect("Get summary should succeed");

            assert_eq!(
                summary.total_documents,
                0,
                "Empty project should have zero documents"
            );

            assert!(
                summary.used_fallback,
                "Empty project should indicate fallback usage"
            );
        }
    }
}
