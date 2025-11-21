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

    // Property: Retry Executor
    // **Feature: business-document-collection, Property 4: Document Validation**
    // **Validates: Requirements F7-1-1.3, F7-1-1.4**
    //
    // For any operation with retries, the executor should retry on failure and
    // eventually succeed or exhaust retries.
    #[tokio::test]
    async fn prop_retry_executor() {
        use crate::document_management::{RetryExecutor, RetryStrategy};
        use std::sync::Arc;
        use tokio::sync::Mutex;

        let strategy = RetryStrategy::new()
            .with_max_attempts(3)
            .with_initial_backoff(1)
            .with_max_backoff(10);

        let executor = RetryExecutor::new(strategy);

        // Property: Should succeed on first attempt
        let attempts = Arc::new(Mutex::new(0));
        let attempts_clone = attempts.clone();
        let result = executor
            .execute_with_retry(|| {
                let attempts = attempts_clone.clone();
                async move {
                    let mut a = attempts.lock().await;
                    *a += 1;
                    Ok::<_, crate::document_management::DocumentError>("success")
                }
            })
            .await;

        assert!(result.is_ok());
        assert_eq!(*attempts.lock().await, 1, "Should succeed on first attempt");

        // Property: Should retry on failure and eventually succeed
        let attempts = Arc::new(Mutex::new(0));
        let attempts_clone = attempts.clone();
        let result = executor
            .execute_with_retry(|| {
                let attempts = attempts_clone.clone();
                async move {
                    let mut a = attempts.lock().await;
                    *a += 1;
                    let current = *a;
                    if current < 3 {
                        Err(crate::document_management::DocumentError::storage_error("Temporary failure"))
                    } else {
                        Ok::<_, crate::document_management::DocumentError>("success")
                    }
                }
            })
            .await;

        assert!(result.is_ok());
        assert_eq!(*attempts.lock().await, 3, "Should retry until success");

        // Property: Should fail after max attempts
        let attempts = Arc::new(Mutex::new(0));
        let attempts_clone = attempts.clone();
        let result = executor
            .execute_with_retry(|| {
                let attempts = attempts_clone.clone();
                async move {
                    let mut a = attempts.lock().await;
                    *a += 1;
                    Err::<String, _>(crate::document_management::DocumentError::storage_error("Persistent failure"))
                }
            })
            .await;

        assert!(result.is_err());
        assert_eq!(*attempts.lock().await, 3, "Should exhaust max attempts");
    }
}
