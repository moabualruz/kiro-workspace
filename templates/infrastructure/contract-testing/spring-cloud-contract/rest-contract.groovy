/**
 * Spring Cloud Contract - REST API Contract Definition
 *
 * This file defines the contract between a consumer and provider service.
 * The provider implements this contract, and consumers use it to generate stubs.
 *
 * Key Concepts:
 * - Provider-driven approach (provider defines contracts)
 * - Contracts are code (Groovy DSL)
 * - Automatic stub generation for consumers
 * - Provider tests generated from contracts
 *
 * File Location: src/test/resources/contracts/rest/
 * Naming Convention: {{feature}}-{{scenario}}.groovy
 *
 * Example: get-user-by-id.groovy
 */

package contracts.rest

import org.springframework.cloud.contract.spec.Contract

/**
 * Contract: Get User by ID
 *
 * This contract defines:
 * - Request: GET /api/users/{id}
 * - Response: 200 OK with user data
 * - Headers: Content-Type: application/json
 *
 * The provider must implement this exact contract.
 */
Contract.make {
    description("Get user by ID")
    
    // Define the request
    request {
        method GET()
        url("/api/users/123")
        headers {
            contentType(applicationJson())
            header("Accept", "application/json")
        }
    }
    
    // Define the response
    response {
        status OK()
        headers {
            contentType(applicationJson())
        }
        body(
            id: 123,
            name: "John Doe",
            email: "john@example.com",
            createdAt: "2024-01-15T10:30:00Z"
        )
    }
}

/**
 * Contract: Create User
 *
 * This contract defines:
 * - Request: POST /api/users with user data
 * - Response: 201 Created with created user
 * - Headers: Content-Type: application/json
 *
 * Multi-Tenant Consideration:
 * - Include tenant ID in request headers
 * - Verify tenant isolation in response
 */
Contract.make {
    description("Create a new user")
    
    request {
        method POST()
        url("/api/users")
        headers {
            contentType(applicationJson())
            header("X-Tenant-ID", "tenant-123")  // Multi-tenant header
        }
        body(
            name: "Jane Smith",
            email: "jane@example.com"
        )
    }
    
    response {
        status CREATED()
        headers {
            contentType(applicationJson())
        }
        body(
            id: 456,
            name: "Jane Smith",
            email: "jane@example.com",
            createdAt: "2024-01-15T11:00:00Z"
        )
    }
}

/**
 * Contract: Get User Not Found
 *
 * Important: Define error cases too!
 * - 404 Not Found
 * - 400 Bad Request
 * - 500 Internal Server Error
 *
 * This ensures both consumer and provider handle errors correctly.
 */
Contract.make {
    description("Get non-existent user returns 404")
    
    request {
        method GET()
        url("/api/users/999")
        headers {
            contentType(applicationJson())
        }
    }
    
    response {
        status NOT_FOUND()
        headers {
            contentType(applicationJson())
        }
        body(
            error: "User not found",
            code: "USER_NOT_FOUND"
        )
    }
}

/**
 * Contract: Update User
 *
 * This contract defines:
 * - Request: PUT /api/users/{id} with updated data
 * - Response: 200 OK with updated user
 * - Headers: Content-Type: application/json
 */
Contract.make {
    description("Update user")
    
    request {
        method PUT()
        url("/api/users/123")
        headers {
            contentType(applicationJson())
            header("X-Tenant-ID", "tenant-123")
        }
        body(
            name: "John Updated",
            email: "john.updated@example.com"
        )
    }
    
    response {
        status OK()
        headers {
            contentType(applicationJson())
        }
        body(
            id: 123,
            name: "John Updated",
            email: "john.updated@example.com",
            updatedAt: "2024-01-15T12:00:00Z"
        )
    }
}

/**
 * Contract: Delete User
 *
 * This contract defines:
 * - Request: DELETE /api/users/{id}
 * - Response: 204 No Content
 */
Contract.make {
    description("Delete user")
    
    request {
        method DELETE()
        url("/api/users/123")
        headers {
            header("X-Tenant-ID", "tenant-123")
        }
    }
    
    response {
        status NO_CONTENT()
    }
}

/**
 * Contract: List Users with Pagination
 *
 * This contract defines:
 * - Request: GET /api/users?page=0&size=10
 * - Response: 200 OK with paginated user list
 * - Headers: Content-Type: application/json
 */
Contract.make {
    description("List users with pagination")
    
    request {
        method GET()
        url("/api/users?page=0&size=10")
        headers {
            contentType(applicationJson())
            header("X-Tenant-ID", "tenant-123")
        }
    }
    
    response {
        status OK()
        headers {
            contentType(applicationJson())
        }
        body(
            content: [
                [
                    id: 123,
                    name: "John Doe",
                    email: "john@example.com"
                ],
                [
                    id: 456,
                    name: "Jane Smith",
                    email: "jane@example.com"
                ]
            ],
            totalElements: 2,
            totalPages: 1,
            currentPage: 0
        )
    }
}

/**
 * Configuration for Spring Cloud Contract
 *
 * Add to build.gradle.kts:
 *
 * plugins {
 *     id 'spring-cloud-contract'
 * }
 *
 * dependencies {
 *     testImplementation 'org.springframework.cloud:spring-cloud-starter-contract-verifier'
 * }
 *
 * contracts {
 *     testFramework = 'JUNIT5'
 *     baseClassForTests = 'com.example.ContractTestBase'
 *     contractsDslDir = 'src/test/resources/contracts'
 *     generatedTestSourcesDir = 'src/test/java'
 * }
 *
 * Run: ./gradlew generateContractTests
 * Verify: ./gradlew contractTest
 */

/**
 * File Structure
 *
 * src/test/resources/contracts/
 * ├── rest/
 * │   ├── get-user-by-id.groovy
 * │   ├── create-user.groovy
 * │   ├── update-user.groovy
 * │   ├── delete-user.groovy
 * │   └── list-users.groovy
 * └── messaging/
 *     ├── user-created-event.groovy
 *     └── user-deleted-event.groovy
 */

/**
 * Stub Generation
 *
 * Spring Cloud Contract automatically generates:
 * 1. Provider tests (verify provider implements contracts)
 * 2. Consumer stubs (mock provider for consumer testing)
 *
 * Stubs are published to artifact repository:
 * - Maven Central
 * - Artifactory
 * - Nexus
 *
 * Consumers download stubs:
 * testImplementation 'com.example:user-service:1.0.0:stubs'
 */

/**
 * CI/CD Integration
 *
 * GitHub Actions workflow:
 *
 * name: Contract Tests
 * on: [push, pull_request]
 *
 * jobs:
 *   verify:
 *     runs-on: ubuntu-latest
 *     steps:
 *       - uses: actions/checkout@v3
 *       - name: Generate contract tests
 *         run: ./gradlew generateContractTests
 *       - name: Run contract tests
 *         run: ./gradlew contractTest
 *       - name: Publish stubs
 *         run: ./gradlew publishStubs
 */
