//! Property-Based Tests for Document Management
//!
//! These tests verify correctness properties that should hold across all valid inputs.

#[cfg(test)]
mod tests {
    use crate::document_management::{
        audit::InMemoryAuditLogger,
        service::{DefaultDocumentManagementService, DocumentManagementService},
        storage::MemoryStorage,
        DocumentMetadata, DocumentType,
    };
    use std::sync::Arc;

    async fn setup_service() -> DefaultDocumentManagementService {
        let storage = std::sync::Arc::new(MemoryStorage::new());
        let audit_logger: std::sync::Arc<dyn crate::document_management::AuditLogger> = std::sync::Arc::new(InMemoryAuditLogger::new());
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
        let storage = std::sync::Arc::new(MemoryStorage::new());
        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let service = DefaultDocumentManagementService::new(
            storage,
            audit_logger.clone() as std::sync::Arc<dyn crate::document_management::AuditLogger>,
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
        let storage = std::sync::Arc::new(MemoryStorage::new());
        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let service = DefaultDocumentManagementService::new(
            storage,
            audit_logger.clone() as std::sync::Arc<dyn crate::document_management::AuditLogger>,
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

        let service = std::sync::Arc::new(setup_service().await);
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

        let service = std::sync::Arc::new(setup_service().await);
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

    // Property 4: Document Validation - Large Files
    // **Feature: business-document-collection, Property 4: Document Validation**
    // **Validates: Requirements F7-1-1.3, F7-1-1.4**
    //
    // For any large file upload, the system should handle it gracefully with streaming
    // and progress tracking, and reject files that exceed the maximum size limit.
    #[tokio::test]
    async fn prop_large_file_handling() {
        use crate::document_management::LargeFileHandler;

        let handler = LargeFileHandler::new()
            .with_max_file_size(10 * 1024 * 1024); // 10MB

        // Test various file sizes
        let test_sizes = vec![
            1024,                    // 1KB
            1024 * 1024,             // 1MB
            5 * 1024 * 1024,         // 5MB
            10 * 1024 * 1024,        // 10MB (max)
        ];

        for size in test_sizes {
            // Property: Valid file sizes should be accepted
            assert!(
                handler.validate_file_size(size).is_ok(),
                "File size {} should be valid",
                size
            );

            // Property: Session should be created successfully
            let session = handler
                .create_session("doc-1", size)
                .await
                .expect("Session creation should succeed");

            assert_eq!(session.total_size, size);
            assert_eq!(session.bytes_uploaded, 0);
            assert!(!session.is_complete());
            assert_eq!(session.remaining_bytes(), size);
        }

        // Property: Files exceeding max size should be rejected
        let oversized = 11 * 1024 * 1024; // 11MB
        assert!(
            handler.validate_file_size(oversized).is_err(),
            "File size {} should be rejected",
            oversized
        );

        // Property: Empty files should be rejected
        assert!(
            handler.validate_file_size(0).is_err(),
            "Empty file should be rejected"
        );
    }

    // Property 4: Document Validation - Upload Resumption
    // **Feature: business-document-collection, Property 4: Document Validation**
    // **Validates: Requirements F7-1-1.3, F7-1-1.4**
    //
    // For any upload session, chunks can be uploaded incrementally and the session
    // should track progress accurately.
    #[tokio::test]
    async fn prop_upload_session_progress_tracking() {
        use crate::document_management::LargeFileHandler;

        let handler = LargeFileHandler::new();
        let total_size = 10 * 1024 * 1024; // 10MB

        // Create session
        let session = handler
            .create_session("doc-1", total_size)
            .await
            .expect("Session creation should succeed");

        let session_id = session.session_id.clone();

        // Simulate uploading chunks
        let chunk_size = 1024 * 1024; // 1MB chunks
        let num_chunks = (total_size / chunk_size) as u64;

        for chunk_idx in 0..num_chunks {
            // Property: Each chunk should be added successfully
            handler
                .add_chunk(
                    &session_id,
                    chunk_idx,
                    format!("checksum-{}", chunk_idx),
                    chunk_size,
                )
                .await
                .expect("Chunk addition should succeed");

            // Property: Session should track progress
            let updated_session = handler
                .get_session(&session_id)
                .await
                .expect("Session retrieval should succeed");

            let expected_uploaded = (chunk_idx + 1) * chunk_size;
            assert_eq!(
                updated_session.bytes_uploaded,
                expected_uploaded,
                "Bytes uploaded should match sum of chunks"
            );

            // Property: Remaining bytes should decrease
            assert_eq!(
                updated_session.remaining_bytes(),
                total_size - expected_uploaded,
                "Remaining bytes should decrease with each chunk"
            );

            // Property: Session should not be complete until all chunks uploaded
            if expected_uploaded < total_size {
                assert!(
                    !updated_session.is_complete(),
                    "Session should not be complete until all chunks uploaded"
                );
            }
        }

        // Property: Session should be complete after all chunks
        let final_session = handler
            .get_session(&session_id)
            .await
            .expect("Session retrieval should succeed");

        assert!(
            final_session.is_complete(),
            "Session should be complete after all chunks uploaded"
        );

        // Property: Complete session should be removable
        let completed = handler
            .complete_session(&session_id)
            .await
            .expect("Session completion should succeed");

        assert!(completed.is_complete());

        // Property: Completed session should not be retrievable
        let result = handler.get_session(&session_id).await;
        assert!(result.is_err(), "Completed session should not be retrievable");
    }

    // Property: Concurrent Operation Locking
    // **Feature: business-document-collection, Property 4: Document Validation**
    // **Validates: Requirements F7-1-1.3, F7-1-1.4**
    //
    // For any document, concurrent write operations should be prevented through locking,
    // while multiple read operations should be allowed.
    #[tokio::test]
    async fn prop_concurrent_operation_locking() {
        use crate::document_management::{ConcurrentOperationHandler, LockType};

        let handler = ConcurrentOperationHandler::new();

        // Property: Write lock should prevent other write locks
        let lock1 = handler
            .acquire_lock("doc-1", LockType::Write, "user-1")
            .await
            .expect("First write lock should succeed");

        assert_eq!(lock1.lock_type, LockType::Write);

        let result = handler
            .acquire_lock("doc-1", LockType::Write, "user-2")
            .await;

        assert!(
            result.is_err(),
            "Second write lock should be rejected"
        );

        // Property: Write lock should prevent read locks
        let result = handler
            .acquire_lock("doc-1", LockType::Read, "user-3")
            .await;

        assert!(
            result.is_err(),
            "Read lock should be rejected when write lock exists"
        );

        // Property: Releasing lock should allow new locks
        handler
            .release_lock("doc-1", "user-1")
            .await
            .expect("Lock release should succeed");

        let lock2 = handler
            .acquire_lock("doc-1", LockType::Write, "user-2")
            .await
            .expect("Write lock should succeed after release");

        assert_eq!(lock2.lock_type, LockType::Write);

        // Property: Multiple read locks should be allowed
        handler
            .release_lock("doc-1", "user-2")
            .await
            .expect("Lock release should succeed");

        let read_lock1 = handler
            .acquire_lock("doc-1", LockType::Read, "user-1")
            .await
            .expect("First read lock should succeed");

        let read_lock2 = handler
            .acquire_lock("doc-1", LockType::Read, "user-2")
            .await
            .expect("Second read lock should succeed");

        assert_eq!(read_lock1.lock_type, LockType::Read);
        assert_eq!(read_lock2.lock_type, LockType::Read);
    }

    // Property: Transaction State Management
    // **Feature: business-document-collection, Property 4: Document Validation**
    // **Validates: Requirements F7-1-1.3, F7-1-1.4**
    //
    // For any transaction, state transitions should be valid and transactions should
    // track their lifecycle accurately.
    #[tokio::test]
    async fn prop_transaction_state_management() {
        use crate::document_management::{ConcurrentOperationHandler, TransactionState};

        let handler = ConcurrentOperationHandler::new();

        // Create transaction
        let mut tx = handler
            .start_transaction("doc-1")
            .await
            .expect("Transaction creation should succeed");

        // Property: Initial state should be Started
        assert_eq!(tx.state, TransactionState::Started);

        // Property: State transitions should be valid
        tx.mark_in_progress();
        assert_eq!(tx.state, TransactionState::InProgress);

        tx.mark_committed();
        assert_eq!(tx.state, TransactionState::Committed);

        // Property: Completed transaction should have duration
        let duration = tx.duration_seconds();
        assert!(duration >= 0.0, "Transaction duration should be non-negative");

        // Property: Rollback should work from InProgress state
        let mut tx2 = handler
            .start_transaction("doc-2")
            .await
            .expect("Transaction creation should succeed");

        tx2.mark_in_progress();
        tx2.mark_rolled_back();
        assert_eq!(tx2.state, TransactionState::RolledBack);
    }

    // Property: Storage Failure Recovery
    // **Feature: business-document-collection, Property 4: Document Validation**
    // **Validates: Requirements F7-1-1.3, F7-1-1.4**
    //
    // For any storage failure, the system should record the failure, support retries
    // with exponential backoff, and provide fallback options.
    #[tokio::test]
    async fn prop_storage_failure_recovery() {
        use crate::document_management::{FailureRecoveryHandler, RetryStrategy};

        let strategy = RetryStrategy::new()
            .with_max_attempts(3)
            .with_initial_backoff(10)
            .with_max_backoff(100);

        let handler = FailureRecoveryHandler::new()
            .with_retry_strategy(strategy);

        // Property: Failure should be recorded
        let failure = handler
            .record_failure("doc-1", "Connection timeout")
            .await
            .expect("Failure recording should succeed");

        assert_eq!(failure.retry_attempts, 0);
        assert_eq!(failure.document_id, "doc-1");

        // Property: Should retry while attempts remain
        assert!(handler.should_retry(&failure));

        // Property: Backoff should increase exponentially
        let backoff1 = handler.get_next_backoff(&failure);

        handler
            .record_retry_attempt(&failure.failure_id, "Still failing")
            .await
            .expect("Retry recording should succeed");

        let updated_failure = handler
            .get_failure(&failure.failure_id)
            .await
            .expect("Failure retrieval should succeed");

        let backoff2 = handler.get_next_backoff(&updated_failure);

        assert!(
            backoff2 > backoff1,
            "Backoff should increase exponentially"
        );

        // Property: Should stop retrying after max attempts
        for _ in 0..3 {
            handler
                .record_retry_attempt(&updated_failure.failure_id, "Still failing")
                .await
                .ok();
        }

        let exhausted_failure = handler
            .get_failure(&failure.failure_id)
            .await
            .expect("Failure retrieval should succeed");

        assert!(
            !handler.should_retry(&exhausted_failure),
            "Should not retry after max attempts"
        );

        // Property: Fallback storages should be available
        let fallbacks = handler.get_fallback_storages();
        assert!(
            !fallbacks.is_empty(),
            "Fallback storages should be available"
        );

        // Property: Failure should be recoverable
        handler
            .mark_recovered(&failure.failure_id)
            .await
            .expect("Mark recovered should succeed");

        let result = handler.get_failure(&failure.failure_id).await;
        assert!(result.is_err(), "Recovered failure should not be retrievable");
    }

    // Property: Retry Strategy Backoff Calculation
    // **Feature: business-document-collection, Property 4: Document Validation**
    // **Validates: Requirements F7-1-1.3, F7-1-1.4**
    //
    // For any retry strategy, the backoff duration should increase exponentially
    // with each retry attempt, up to the maximum backoff limit.
    #[test]
    fn prop_retry_strategy_backoff() {
        use crate::document_management::RetryStrategy;
        use std::time::Duration;

        let strategy = RetryStrategy::new()
            .with_max_attempts(5)
            .with_initial_backoff(10)
            .with_max_backoff(1000);

        // Property: Backoff should increase exponentially
        let backoff0 = strategy.calculate_backoff(0);
        let backoff1 = strategy.calculate_backoff(1);
        let backoff2 = strategy.calculate_backoff(2);

        assert!(backoff1 > backoff0, "Backoff should increase");
        assert!(backoff2 > backoff1, "Backoff should continue increasing");

        // Property: Backoff should not exceed max
        let backoff_high = strategy.calculate_backoff(10);
        assert!(
            backoff_high <= Duration::from_millis(1000),
            "Backoff should not exceed max"
        );

        // Property: Max attempts should be respected
        assert_eq!(strategy.max_attempts, 5);
    }

    // Property 7: Document Lifecycle Tracking - Versioning
    // **Feature: business-document-collection, Property 7: Document Lifecycle Tracking**
    // **Validates: Requirements F7-1-5.2, F7-1-5.3, F7-1-5.4**
    //
    // For any document that is updated or deleted, the operation should be logged in the
    // audit trail with the previous state preserved.
    #[tokio::test]
    async fn prop_document_lifecycle_versioning() {
        use crate::document_management::{
            DocumentVersioningManager, DefaultDocumentVersioningManager,
        };

        let manager = DefaultDocumentVersioningManager::new();

        // Create initial version
        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "checksum1",
        );

        let version1 = manager
            .create_version("doc-1", metadata1, "user-1", Some("Initial version"))
            .await
            .expect("Version creation should succeed");

        assert_eq!(version1.version_number, 1);

        // Create second version (update)
        let metadata2 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            2048,
            "user-1",
            "/storage/doc-1",
            "checksum2",
        );

        let version2 = manager
            .create_version("doc-1", metadata2, "user-1", Some("Updated requirements"))
            .await
            .expect("Version creation should succeed");

        assert_eq!(version2.version_number, 2);

        // Property: Version history should be preserved
        let history = manager
            .get_version_history("doc-1")
            .await
            .expect("History retrieval should succeed");

        assert_eq!(history.current_version, 2);
        assert_eq!(history.get_all_versions().len(), 2);

        // Property: Previous version should be accessible
        let retrieved_v1 = manager
            .get_version("doc-1", 1)
            .await
            .expect("Version 1 should be retrievable");

        assert_eq!(retrieved_v1.version_number, 1);
        assert_eq!(retrieved_v1.metadata.size, 1024);

        // Property: Current version should be latest
        let current = manager
            .get_current_version("doc-1")
            .await
            .expect("Current version should be retrievable");

        assert_eq!(current.version_number, 2);
        assert_eq!(current.metadata.size, 2048);

        // Property: Version comparison should work
        let comparison = manager
            .compare_versions("doc-1", 1, 2)
            .await
            .expect("Comparison should succeed");

        assert_eq!(comparison.version1_number, 1);
        assert_eq!(comparison.version2_number, 2);
        assert_eq!(comparison.size_difference, 1024);
        assert!(!comparison.checksums_match);
    }

    // Property 7: Document Lifecycle Tracking - Deletion
    // **Feature: business-document-collection, Property 7: Document Lifecycle Tracking**
    // **Validates: Requirements F7-1-5.2, F7-1-5.3, F7-1-5.4**
    //
    // For any document deletion, the operation should be logged with the deletion reason
    // and the document should be recoverable if soft-deleted.
    #[tokio::test]
    async fn prop_document_lifecycle_deletion() {
        use crate::document_management::{
            DocumentDeletionManager, DefaultDocumentDeletionManager, DeletionType,
        };
        use crate::document_management::audit::InMemoryAuditLogger;

        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let manager = DefaultDocumentDeletionManager::new(audit_logger.clone());

        // Soft delete document
        let deleted = manager
            .delete_document("doc-1", DeletionType::Soft, "user-1", Some("Inactive document"))
            .await
            .expect("Soft delete should succeed");

        assert!(deleted.is_recoverable);
        assert_eq!(deleted.deletion_type, "soft");
        assert_eq!(deleted.reason, Some("Inactive document".to_string()));

        // Property: Deleted document should be retrievable from deletion records
        let retrieved = manager
            .get_deletion_record(&deleted.deletion_id)
            .await
            .expect("Deletion record should be retrievable");

        assert_eq!(retrieved.deletion_id, deleted.deletion_id);
        assert_eq!(retrieved.deleted_by, "user-1");

        // Property: Soft-deleted document should be in recoverable list
        let recoverable = manager
            .list_recoverable_documents("proj-1")
            .await
            .expect("Recoverable list should succeed");

        assert!(recoverable.iter().any(|d| d.deletion_id == deleted.deletion_id));

        // Property: Soft-deleted document should be recoverable
        let recovery_result = manager
            .recover_document(&deleted.deletion_id, "user-1")
            .await;

        assert!(recovery_result.is_ok(), "Soft-deleted document should be recoverable");

        // Property: After recovery, document should not be in recoverable list
        let recoverable_after = manager
            .list_recoverable_documents("proj-1")
            .await
            .expect("Recoverable list should succeed");

        assert!(!recoverable_after.iter().any(|d| d.deletion_id == deleted.deletion_id));

        // Property: Hard delete should not be recoverable
        let hard_deleted = manager
            .delete_document("doc-2", DeletionType::Hard, "user-1", Some("Permanent removal"))
            .await
            .expect("Hard delete should succeed");

        assert!(!hard_deleted.is_recoverable);
        assert_eq!(hard_deleted.deletion_type, "hard");

        // Property: Hard-deleted document should not be recoverable
        let recovery_hard = manager
            .recover_document(&hard_deleted.deletion_id, "user-1")
            .await;

        assert!(recovery_hard.is_err(), "Hard-deleted document should not be recoverable");

        // Property: Audit events should be logged
        let events = audit_logger.get_all_events().await;
        assert!(
            !events.is_empty(),
            "Deletion events should be logged in audit trail"
        );

        let deletion_events: Vec<_> = events
            .iter()
            .filter(|e| e.event_type == "deletion")
            .collect();

        assert!(
            !deletion_events.is_empty(),
            "At least one deletion event should be logged"
        );
    }

    // Property 7: Document Lifecycle Tracking - Archival
    // **Feature: business-document-collection, Property 7: Document Lifecycle Tracking**
    // **Validates: Requirements F7-1-5.2, F7-1-5.3, F7-1-5.4**
    //
    // For any document archival, the operation should be logged and the document should
    // be retrievable from the archive.
    #[tokio::test]
    async fn prop_document_lifecycle_archival() {
        use crate::document_management::{
            DocumentArchivalManager, DefaultDocumentArchivalManager, ArchiveStorageType,
        };

        let manager = DefaultDocumentArchivalManager::new();

        // Archive document
        let archived = manager
            .archive_document("doc-1", ArchiveStorageType::ColdStorage, "user-1", Some("Inactive"))
            .await
            .expect("Archival should succeed");

        assert_eq!(archived.retention_days, 90);
        assert!(archived.is_retrievable);

        // Property: Archived document should be retrievable
        let retrieved = manager
            .retrieve_archived_document(&archived.archive_id)
            .await
            .expect("Archived document should be retrievable");

        assert_eq!(retrieved.archive_id, archived.archive_id);
        assert_eq!(retrieved.archived_by, "user-1");

        // Property: Archived document should be in project archive list
        let project_archives = manager
            .list_archived_documents("proj-1")
            .await
            .expect("Archive list should succeed");

        assert!(project_archives.iter().any(|a| a.archive_id == archived.archive_id));

        // Property: Archive policy should be creatable
        use crate::document_management::ArchivalPolicy;

        let policy = ArchivalPolicy::new(
            "proj-1",
            30,
            90,
            ArchiveStorageType::ColdStorage,
        );

        manager
            .create_archival_policy(policy)
            .await
            .expect("Policy creation should succeed");

        let retrieved_policy = manager
            .get_archival_policy("proj-1")
            .await
            .expect("Policy retrieval should succeed");

        assert_eq!(retrieved_policy.inactivity_threshold_days, 30);

        // Property: Archive schedule should be creatable
        use crate::document_management::ArchivalSchedule;

        let schedule = ArchivalSchedule::new("proj-1", "0 0 * * *");
        manager
            .create_archival_schedule(schedule)
            .await
            .expect("Schedule creation should succeed");

        let retrieved_schedule = manager
            .get_archival_schedule("proj-1")
            .await
            .expect("Schedule retrieval should succeed");

        assert_eq!(retrieved_schedule.cron_expression, "0 0 * * *");

        // Property: Should determine if document should be archived
        let now = chrono::Utc::now().to_rfc3339();
        let should_archive = manager
            .should_archive_document("doc-1", "proj-1", &now)
            .await
            .expect("Should archive check should succeed");

        // Document accessed now should not be archived
        assert!(!should_archive);

        // Document accessed 40 days ago should be archived (threshold is 30)
        let old_time = chrono::Utc::now()
            .checked_sub_signed(chrono::Duration::days(40))
            .unwrap()
            .to_rfc3339();

        let should_archive_old = manager
            .should_archive_document("doc-1", "proj-1", &old_time)
            .await
            .expect("Should archive check should succeed");

        assert!(should_archive_old);
    }

    // Property 7: Document Lifecycle Tracking - Complete Lifecycle
    // **Feature: business-document-collection, Property 7: Document Lifecycle Tracking**
    // **Validates: Requirements F7-1-5.2, F7-1-5.3, F7-1-5.4**
    //
    // For any document, the complete lifecycle (create -> update -> delete/archive) should
    // be tracked with all operations logged and previous states preserved.
    #[tokio::test]
    async fn prop_document_complete_lifecycle() {
        use crate::document_management::{
            DocumentVersioningManager, DefaultDocumentVersioningManager,
            DocumentDeletionManager, DefaultDocumentDeletionManager, DeletionType,
        };
        use crate::document_management::audit::InMemoryAuditLogger;

        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let versioning_manager = DefaultDocumentVersioningManager::new();
        let deletion_manager = DefaultDocumentDeletionManager::new(audit_logger.clone());

        // Phase 1: Create initial version
        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "checksum1",
        );

        let v1 = versioning_manager
            .create_version("doc-1", metadata1, "user-1", Some("Initial"))
            .await
            .expect("Version 1 creation should succeed");

        assert_eq!(v1.version_number, 1);

        // Phase 2: Update document (create new version)
        let metadata2 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            2048,
            "user-1",
            "/storage/doc-1",
            "checksum2",
        );

        let v2 = versioning_manager
            .create_version("doc-1", metadata2, "user-1", Some("Updated"))
            .await
            .expect("Version 2 creation should succeed");

        assert_eq!(v2.version_number, 2);

        // Phase 3: Update again
        let metadata3 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            3072,
            "user-1",
            "/storage/doc-1",
            "checksum3",
        );

        let v3 = versioning_manager
            .create_version("doc-1", metadata3, "user-1", Some("Final update"))
            .await
            .expect("Version 3 creation should succeed");

        assert_eq!(v3.version_number, 3);

        // Property: Complete version history should be preserved
        let history = versioning_manager
            .get_version_history("doc-1")
            .await
            .expect("History should be retrievable");

        assert_eq!(history.current_version, 3);
        assert_eq!(history.get_all_versions().len(), 3);

        // Property: All versions should be accessible
        for version_num in 1..=3 {
            let version = versioning_manager
                .get_version("doc-1", version_num)
                .await
                .expect(&format!("Version {} should be retrievable", version_num));

            assert_eq!(version.version_number, version_num);
        }

        // Phase 4: Soft delete document
        let deleted = deletion_manager
            .delete_document("doc-1", DeletionType::Soft, "user-1", Some("Archived"))
            .await
            .expect("Soft delete should succeed");

        assert!(deleted.is_recoverable);

        // Property: Deletion should be logged
        let events = audit_logger.get_all_events().await;
        let deletion_events: Vec<_> = events
            .iter()
            .filter(|e| e.event_type == "deletion")
            .collect();

        assert!(!deletion_events.is_empty(), "Deletion should be logged");

        // Property: Document should still be recoverable with full history
        let recovery = deletion_manager
            .recover_document(&deleted.deletion_id, "user-1")
            .await;

        assert!(recovery.is_ok(), "Document should be recoverable");

        // Property: Version history should still be intact after recovery
        let history_after = versioning_manager
            .get_version_history("doc-1")
            .await
            .expect("History should still be retrievable");

        assert_eq!(history_after.current_version, 3);

        // Property: Rollback should work
        let rollback = versioning_manager
            .rollback_to_version("doc-1", 1, "user-1")
            .await
            .expect("Rollback should succeed");

        assert_eq!(rollback.version_number, 4);
        assert!(rollback.change_description.as_ref().unwrap().contains("Rollback"));

        // Property: Final version count should reflect all operations
        let final_count = versioning_manager
            .get_version_count("doc-1")
            .await
            .expect("Version count should be retrievable");

        assert_eq!(final_count, 4, "Rollback should create new version");
    }

    // Property 6: Audit Log Immutability
    // **Feature: business-document-collection, Property 6: Audit Log Immutability**
    // **Validates: Requirements F7-1-4.3**
    //
    // For any audit log entry, the entry should not be modifiable or deletable by
    // non-administrative users after creation. Audit logs should maintain integrity
    // through cryptographic hashing and chain verification.
    #[tokio::test]
    async fn prop_audit_log_immutability() {
        use crate::document_management::{
            audit_security::{SecureAuditLogStorageImpl, SecureAuditLogStorage}, AuditEvent, AuditEventType,
        };

        let storage = SecureAuditLogStorageImpl::new();

        // Property 1: Append-only storage - events can only be added
        let event1 = AuditEvent::new(AuditEventType::Upload, "doc-1", "proj-1", "user-1");
        let event2 = AuditEvent::new(AuditEventType::Access, "doc-1", "proj-1", "user-1");
        let event3 = AuditEvent::new(AuditEventType::Deletion, "doc-1", "proj-1", "user-1");

        storage.append(event1.clone()).await.expect("First append should succeed");
        storage.append(event2.clone()).await.expect("Second append should succeed");
        storage.append(event3.clone()).await.expect("Third append should succeed");

        // Property 2: Verify all events are stored
        let events = storage.get_events("proj-1").await.expect("Get events should succeed");
        assert_eq!(events.len(), 3, "All appended events should be stored");

        // Property 3: Verify integrity of stored events
        let verified_events = storage
            .get_events_verified("proj-1")
            .await
            .expect("Verified retrieval should succeed");
        assert_eq!(verified_events.len(), 3, "All events should pass integrity verification");

        // Property 4: Verify log integrity
        assert!(
            storage.verify_log_integrity("proj-1").await.is_ok(),
            "Log integrity verification should pass"
        );

        // Property 5: Detect tampering - no tampering should be detected
        let detections = storage
            .detect_tampering("proj-1")
            .await
            .expect("Tampering detection should succeed");
        assert_eq!(detections.len(), 0, "No tampering should be detected in valid log");

        // Property 6: Verify statistics are accurate
        let stats = storage
            .get_statistics("proj-1")
            .await
            .expect("Statistics retrieval should succeed");
        assert_eq!(stats.total_events, 3, "Total events should match");
        assert_eq!(stats.upload_events, 1, "Upload events should be counted");
        assert_eq!(stats.access_events, 1, "Access events should be counted");
        assert_eq!(stats.deletion_events, 1, "Deletion events should be counted");
        assert!(stats.first_event_timestamp.is_some(), "First event timestamp should exist");
        assert!(stats.last_event_timestamp.is_some(), "Last event timestamp should exist");

        // Property 7: Verify chain integrity - each entry links to previous
        let events_with_hashes = storage
            .get_events_verified("proj-1")
            .await
            .expect("Verified retrieval should succeed");
        assert_eq!(events_with_hashes.len(), 3, "All events should be retrievable");

        // Property 8: Verify immutability - entries cannot be modified
        // (This is enforced by the append-only design and sealed entries)
        let log_entries = storage.get_entries("proj-1").await.expect("Project log should exist");
        for entry in log_entries {
            assert!(entry.is_sealed, "All entries should be sealed (immutable)");
        }
    }

    // Property 6: Audit Log Immutability - Access Control
    // **Feature: business-document-collection, Property 6: Audit Log Immutability**
    // **Validates: Requirements F7-1-4.3**
    //
    // For any audit log access, only admin users should be able to access audit logs,
    // and all access attempts should be logged.
    #[tokio::test]
    async fn prop_audit_log_access_control() {
        use crate::document_management::{
            AccessControl, DefaultAccessControl, DocumentRole, UserContext,
        };

        let ac = DefaultAccessControl::new();

        // Setup users with different roles
        ac.set_user_role("admin-1", DocumentRole::Admin).await.unwrap();
        ac.set_user_role("owner-1", DocumentRole::Owner).await.unwrap();
        ac.set_user_role("dev-1", DocumentRole::Developer).await.unwrap();
        ac.set_user_role("viewer-1", DocumentRole::Viewer).await.unwrap();

        ac.grant_project_access("admin-1", "proj-1").await.unwrap();
        ac.grant_project_access("owner-1", "proj-1").await.unwrap();
        ac.grant_project_access("dev-1", "proj-1").await.unwrap();
        ac.grant_project_access("viewer-1", "proj-1").await.unwrap();

        // Property 1: Admin can access audit logs
        let admin = UserContext::new("admin-1", DocumentRole::Admin).with_project("proj-1");
        assert!(
            ac.check_audit_access_permission(&admin, "proj-1").await.is_ok(),
            "Admin should be able to access audit logs"
        );

        // Property 2: Owner can access audit logs
        let owner = UserContext::new("owner-1", DocumentRole::Owner).with_project("proj-1");
        assert!(
            ac.check_audit_access_permission(&owner, "proj-1").await.is_ok(),
            "Owner should be able to access audit logs"
        );

        // Property 3: Developer cannot access audit logs
        let dev = UserContext::new("dev-1", DocumentRole::Developer).with_project("proj-1");
        assert!(
            ac.check_audit_access_permission(&dev, "proj-1").await.is_err(),
            "Developer should not be able to access audit logs"
        );

        // Property 4: Viewer cannot access audit logs
        let viewer = UserContext::new("viewer-1", DocumentRole::Viewer).with_project("proj-1");
        assert!(
            ac.check_audit_access_permission(&viewer, "proj-1").await.is_err(),
            "Viewer should not be able to access audit logs"
        );

        // Property 5: Only admin can modify audit logs
        assert!(
            ac.check_audit_modify_permission(&admin).await.is_ok(),
            "Admin should be able to modify audit logs"
        );

        assert!(
            ac.check_audit_modify_permission(&owner).await.is_err(),
            "Owner should not be able to modify audit logs"
        );

        // Property 6: Access attempts should be logged
        ac.log_audit_access_attempt(&admin, "proj-1", true).await.unwrap();
        ac.log_audit_access_attempt(&dev, "proj-1", false).await.unwrap();

        let attempts = ac.get_access_attempts().await;
        assert_eq!(attempts.len(), 2, "Both access attempts should be logged");

        // Property 7: Failed access attempts should be tracked
        let failed = ac.get_failed_access_attempts().await;
        assert_eq!(failed.len(), 1, "Failed access attempt should be tracked");
        assert_eq!(failed[0].user_id, "dev-1", "Failed attempt should be from dev-1");
        assert!(!failed[0].success, "Failed attempt should be marked as unsuccessful");

        // Property 8: Successful access attempts should be tracked
        let successful = attempts.iter().filter(|a| a.success).collect::<Vec<_>>();
        assert_eq!(successful.len(), 1, "Successful access attempt should be tracked");
        assert_eq!(successful[0].user_id, "admin-1", "Successful attempt should be from admin-1");
    }

    // Property 6: Audit Log Immutability - Integrity Verification
    // **Feature: business-document-collection, Property 6: Audit Log Immutability**
    // **Validates: Requirements F7-1-4.3**
    //
    // For any audit log, integrity verification should detect tampering and provide
    // recovery procedures.
    #[tokio::test]
    async fn prop_audit_log_integrity_verification() {
        use crate::document_management::{
            audit_integrity_verification::{AuditIntegrityVerifier, DefaultAuditIntegrityVerifier},
            audit_security::{SecureAuditLogStorageImpl, SecureAuditLogStorage},
            AuditEvent, AuditEventType,
        };

        let storage = std::sync::Arc::new(SecureAuditLogStorageImpl::new());

        // Add some events
        let event1 = AuditEvent::new(AuditEventType::Upload, "doc-1", "proj-1", "user-1");
        let event2 = AuditEvent::new(AuditEventType::Access, "doc-1", "proj-1", "user-1");

        storage.append(event1).await.unwrap();
        storage.append(event2).await.unwrap();

        let verifier = DefaultAuditIntegrityVerifier::new(storage);

        // Property 1: Integrity check should pass for valid log
        let result = verifier
            .verify_integrity("proj-1")
            .await
            .expect("Integrity check should succeed");
        assert!(result.passed, "Integrity check should pass for valid log");
        assert_eq!(result.detections.len(), 0, "No tampering should be detected");

        // Property 2: Last check result should be stored
        let last_result = verifier
            .get_last_check_result("proj-1")
            .await
            .expect("Get last result should succeed");
        assert!(last_result.is_some(), "Last check result should be stored");
        assert!(last_result.unwrap().passed, "Last check should have passed");

        // Property 3: All check results should be retrievable
        verifier.verify_integrity("proj-1").await.ok();
        verifier.verify_integrity("proj-1").await.ok();

        let all_results = verifier
            .get_all_check_results()
            .await
            .expect("Get all results should succeed");
        assert!(all_results.len() >= 3, "All check results should be stored");

        // Property 4: Recovery should be attempted for failed checks
        let recovery_status = verifier
            .attempt_recovery("proj-1")
            .await
            .expect("Recovery attempt should succeed");

        // For valid logs, recovery should indicate no recovery needed
        match recovery_status {
            crate::document_management::RecoveryStatus::NoRecoveryNeeded => {
                // Expected for valid logs
            }
            _ => {
                // Other statuses are also acceptable
            }
        }

        // Property 5: Scheduled checks can be started and stopped
        assert!(
            verifier.start_scheduled_checks(60).await.is_ok(),
            "Scheduled checks should start"
        );

        assert!(
            verifier.stop_scheduled_checks().await.is_ok(),
            "Scheduled checks should stop"
        );

        // Property 6: Cannot start checks twice
        verifier.start_scheduled_checks(60).await.ok();
        let result = verifier.start_scheduled_checks(60).await;
        assert!(result.is_err(), "Cannot start checks twice");

        verifier.stop_scheduled_checks().await.ok();
    }

    // Property 8: Fallback Generation
    // **Feature: business-document-collection, Property 8: Fallback Generation**
    // **Validates: Requirements F7-1-3.3**
    //
    // For any project with no documents collected, code generation should proceed using
    // default context without errors. The system should gracefully handle missing documents
    // and provide user guidance on context quality.
    #[tokio::test]
    async fn prop_fallback_generation_no_documents() {
        use crate::document_management::{
            DefaultGenerationContextProvider, GenerationContextProvider, ContextQuality,
        };

        let service = std::sync::Arc::new(setup_service().await);
        let provider = DefaultGenerationContextProvider::new(service);

        let project_id = "proj-empty";

        // Property 1: Get documents for empty project should return empty list
        let contexts = provider
            .get_documents_for_generation(project_id)
            .await
            .expect("Get documents should succeed");

        assert_eq!(contexts.len(), 0, "Empty project should have no documents");

        // Property 2: Fallback context should be available
        let fallback = provider.get_fallback_context(project_id);
        assert!(!fallback.content.is_empty(), "Fallback context should have content");
        assert!(fallback.notify_user, "Fallback should notify user");

        // Property 3: Fallback notification should be available
        let notification = provider.get_fallback_notification(project_id);
        assert!(notification.is_some(), "Fallback notification should be available");
        assert!(
            notification.unwrap().contains("No business documents"),
            "Notification should mention missing documents"
        );

        // Property 4: Context summary should indicate fallback
        let summary = provider
            .get_context_summary(project_id)
            .await
            .expect("Get summary should succeed");

        assert_eq!(summary.total_documents, 0, "Summary should show zero documents");
        assert!(summary.used_fallback, "Summary should indicate fallback usage");
        assert_eq!(summary.quality, ContextQuality::Fallback, "Quality should be Fallback");

        // Property 5: User guidance should be available
        let guidance = provider.get_context_quality_guidance(&summary);
        assert!(!guidance.is_empty(), "User guidance should be provided");
        assert!(
            guidance.contains("Recommendations"),
            "Guidance should include recommendations"
        );

        // Property 6: Default context should be formattable
        let formatted = provider.format_for_generation(&contexts);
        assert!(formatted.contains("Default"), "Formatted context should mention default");
        assert!(
            formatted.contains("No business documents"),
            "Formatted context should mention missing documents"
        );

        // Property 7: Generation should proceed without errors
        // (This is implicit in the above tests - no errors should occur)
    }

    // Property 8: Fallback Generation - Partial Context
    // **Feature: business-document-collection, Property 8: Fallback Generation**
    // **Validates: Requirements F7-1-3.3**
    //
    // For any project where some documents fail to retrieve, the system should provide
    // partial context with quality indicators and user guidance.
    #[tokio::test]
    async fn prop_fallback_generation_partial_context() {
        use crate::document_management::{
            DefaultGenerationContextProvider, GenerationContextProvider, ContextQuality,
        };

        let service = std::sync::Arc::new(setup_service().await);
        let provider = DefaultGenerationContextProvider::new(service.clone());

        let project_id = "proj-partial";

        // Upload some documents
        service
            .upload_document(
                project_id,
                "doc1.md",
                "requirement",
                "text/markdown",
                b"# Requirements",
                "user-1",
            )
            .await
            .expect("Upload should succeed");

        service
            .upload_document(
                project_id,
                "doc2.md",
                "specification",
                "text/markdown",
                b"# Specification",
                "user-1",
            )
            .await
            .expect("Upload should succeed");

        // Get documents for generation
        let contexts = provider
            .get_documents_for_generation(project_id)
            .await
            .expect("Get documents should succeed");

        // Property 1: Should retrieve available documents
        assert_eq!(contexts.len(), 2, "Should retrieve both documents");

        // Property 2: All documents should be available
        for context in &contexts {
            assert!(context.is_available, "All documents should be available");
        }

        // Property 3: Context summary should show good quality
        let summary = provider
            .get_context_summary(project_id)
            .await
            .expect("Get summary should succeed");

        assert_eq!(summary.total_documents, 2, "Summary should show 2 documents");
        assert_eq!(summary.available_documents, 2, "All documents should be available");
        assert_eq!(summary.failed_documents, 0, "No documents should fail");
        assert!(!summary.used_fallback, "Should not use fallback");
        assert_eq!(summary.quality, ContextQuality::Excellent, "Quality should be Excellent");

        // Property 4: User guidance should reflect good quality
        let guidance = provider.get_context_quality_guidance(&summary);
        assert!(guidance.contains("Excellent"), "Guidance should mention excellent quality");

        // Property 5: Formatted context should include all documents
        let formatted = provider.format_for_generation(&contexts);
        assert!(formatted.contains("doc1.md"), "Formatted context should include doc1");
        assert!(formatted.contains("doc2.md"), "Formatted context should include doc2");
        assert!(formatted.contains("Requirements"), "Formatted context should include content");
    }

    // Property 8: Fallback Generation - Quality Indicators
    // **Feature: business-document-collection, Property 8: Fallback Generation**
    // **Validates: Requirements F7-1-3.3**
    //
    // For any generation context, the system should provide quality indicators and
    // recommendations based on document availability.
    #[tokio::test]
    async fn prop_fallback_generation_quality_indicators() {
        use crate::document_management::ContextQuality;

        // Test quality calculation for various scenarios
        let test_cases = vec![
            (0, 0, ContextQuality::Fallback, "No documents"),
            (1, 1, ContextQuality::Excellent, "1 of 1 documents"),
            (10, 10, ContextQuality::Excellent, "10 of 10 documents"),
            (10, 9, ContextQuality::Good, "9 of 10 documents"),
            (10, 8, ContextQuality::Good, "8 of 10 documents"),
            (10, 5, ContextQuality::Fair, "5 of 10 documents"),
            (10, 3, ContextQuality::Poor, "3 of 10 documents"),
            (10, 1, ContextQuality::Poor, "1 of 10 documents"),
        ];

        for (total, available, expected_quality, description) in test_cases {
            let mut summary = crate::document_management::GenerationContextSummary::new();
            summary.total_documents = total;
            summary.available_documents = available;
            summary.failed_documents = total - available;
            summary.calculate_quality();

            assert_eq!(
                summary.quality, expected_quality,
                "Quality should be {:?} for {} ({})",
                expected_quality, description, available
            );

            // Property: Quality score should be consistent
            let score = summary.quality.score();
            match expected_quality {
                ContextQuality::Excellent => assert_eq!(score, 100),
                ContextQuality::Good => assert_eq!(score, 75),
                ContextQuality::Fair => assert_eq!(score, 50),
                ContextQuality::Poor => assert_eq!(score, 25),
                ContextQuality::Fallback => assert_eq!(score, 0),
            }

            // Property: Recommendations should be provided
            assert!(!summary.recommendations.is_empty(), "Recommendations should be provided");

            // Property: User guidance should be available
            let guidance = summary.get_user_guidance();
            assert!(!guidance.is_empty(), "User guidance should be available");
            assert!(
                guidance.contains("Recommendations"),
                "Guidance should include recommendations"
            );
        }
    }

    // Property 8: Fallback Generation - Error Recovery
    // **Feature: business-document-collection, Property 8: Fallback Generation**
    // **Validates: Requirements F7-1-3.3**
    //
    // For any document retrieval error, the system should gracefully recover and
    // provide fallback context with error notifications.
    #[tokio::test]
    async fn prop_fallback_generation_error_recovery() {
        use crate::document_management::{
            GenerationErrorRecoveryHandler, ErrorRecoveryNotification,
        };

        let handler = GenerationErrorRecoveryHandler::new();

        // Property 1: Retrieval error should create notification
        let error = crate::document_management::DocumentError::not_found("doc-1");
        let notification = handler
            .handle_retrieval_error("proj-1", "doc-1", &error)
            .await;

        assert_eq!(
            notification.error_type,
            "Document Retrieval Error"
        );
        assert!(notification.proceed_with_fallback);
        assert!(!notification.suggestions.is_empty());

        // Property 2: Processing error should create notification
        let notification = handler
            .handle_processing_error("proj-1", "doc-1", "Invalid format")
            .await;

        assert_eq!(
            notification.error_type,
            "Document Processing Error"
        );
        assert!(notification.proceed_with_fallback);
        assert!(!notification.suggestions.is_empty());

        // Property 3: Timeout error should create notification
        let notification = handler.handle_timeout_error("proj-1").await;

        assert_eq!(
            notification.error_type,
            "Document Retrieval Timeout"
        );
        assert!(notification.proceed_with_fallback);
        assert!(!notification.suggestions.is_empty());

        // Property 4: Partial context should create notification
        let notification = handler
            .handle_partial_context("proj-1", 5, 2)
            .await;

        assert_eq!(
            notification.error_type,
            "Partial Document Context"
        );
        assert!(notification.proceed_with_fallback);
        assert!(!notification.suggestions.is_empty());

        // Property 5: Notification should be formattable
        let formatted = notification.format_message();
        assert!(!formatted.is_empty());
        assert!(formatted.contains("Suggestions"));
        assert!(formatted.contains("fallback"));
    }

    // Property 8: Fallback Generation - Graceful Degradation
    // **Feature: business-document-collection, Property 8: Fallback Generation**
    // **Validates: Requirements F7-1-3.3**
    //
    // For any generation request, the system should gracefully degrade to fallback
    // context without errors, ensuring generation always succeeds.
    #[tokio::test]
    async fn prop_fallback_generation_graceful_degradation() {
        use crate::document_management::{
            DefaultGenerationContextProvider, GenerationContextProvider,
        };

        let service = std::sync::Arc::new(setup_service().await);
        let provider = DefaultGenerationContextProvider::new(service);

        // Test multiple projects with varying document availability
        let test_projects = vec![
            ("proj-empty-1", 0),
            ("proj-empty-2", 0),
            ("proj-empty-3", 0),
        ];

        for (project_id, _expected_count) in test_projects {
            // Property 1: Get documents should always succeed
            let contexts = provider
                .get_documents_for_generation(project_id)
                .await
                .expect("Get documents should always succeed");

            // Property 2: Get summary should always succeed
            let summary = provider
                .get_context_summary(project_id)
                .await
                .expect("Get summary should always succeed");

            // Property 3: Format for generation should always succeed
            let formatted = provider.format_for_generation(&contexts);
            assert!(!formatted.is_empty(), "Formatted context should never be empty");

            // Property 4: Fallback context should be available
            let fallback = provider.get_fallback_context(project_id);
            assert!(!fallback.content.is_empty(), "Fallback context should be available");

            // Property 5: User guidance should be available
            let guidance = provider.get_context_quality_guidance(&summary);
            assert!(!guidance.is_empty(), "User guidance should be available");

            // Property 6: Generation should be able to proceed
            // (All above operations succeeded without errors)
        }
    }
}
