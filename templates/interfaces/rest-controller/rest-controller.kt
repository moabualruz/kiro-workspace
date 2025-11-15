package {{package}}.interfaces.http

// Spring Boot imports
import org.springframework.http.HttpStatus
import org.springframework.http.ResponseEntity
import org.springframework.web.bind.annotation.*
import org.springframework.validation.annotation.Validated
import javax.validation.Valid
import io.swagger.v3.oas.annotations.Operation
import io.swagger.v3.oas.annotations.responses.ApiResponse
import io.swagger.v3.oas.annotations.responses.ApiResponses
import io.swagger.v3.oas.annotations.tags.Tag

// Ktor imports (alternative)
// import io.ktor.server.application.*
// import io.ktor.server.request.*
// import io.ktor.server.response.*
// import io.ktor.server.routing.*
// import io.ktor.http.*

import {{package}}.application.usecases.*
import {{package}}.application.commands.*
import {{package}}.application.queries.*
import {{package}}.interfaces.http.dto.*

/**
 * REST Controller for {{EntityName}} operations.
 * 
 * This controller is a primary adapter in hexagonal architecture.
 * It handles HTTP requests/responses and delegates business logic to use cases.
 * 
 * Responsibilities:
 * - Route HTTP requests to appropriate handlers
 * - Validate incoming requests
 * - Invoke application layer use cases
 * - Map domain results to HTTP responses
 * - Handle errors and return appropriate status codes
 */
@RestController
@RequestMapping("/api/v1/{{entity-name}}s")
@Validated
@Tag(name = "{{EntityName}}", description = "{{EntityName}} management endpoints")
class {{EntityName}}Controller(
    private val create{{EntityName}}UseCase: Create{{EntityName}}UseCase,
    private val get{{EntityName}}UseCase: Get{{EntityName}}UseCase,
    private val update{{EntityName}}UseCase: Update{{EntityName}}UseCase,
    private val delete{{EntityName}}UseCase: Delete{{EntityName}}UseCase,
    private val list{{EntityName}}sUseCase: List{{EntityName}}sUseCase
) {

    /**
     * Create a new {{entityName}}.
     * 
     * @param request The {{entityName}} creation request
     * @return The created {{entityName}} with HTTP 201 status
     */
    @PostMapping
    @Operation(summary = "Create a new {{entityName}}", description = "Creates a new {{entityName}} with the provided data")
    @ApiResponses(
        value = [
            ApiResponse(responseCode = "201", description = "{{EntityName}} created successfully"),
            ApiResponse(responseCode = "400", description = "Invalid request data"),
            ApiResponse(responseCode = "500", description = "Internal server error")
        ]
    )
    fun create{{EntityName}}(
        @Valid @RequestBody request: Create{{EntityName}}Request
    ): ResponseEntity<{{EntityName}}Response> {
        return try {
            val command = Create{{EntityName}}Command(
                title = request.title,
                description = request.description
                // Add other fields as needed
            )
            
            val {{entityName}} = create{{EntityName}}UseCase.execute(command)
            val response = {{EntityName}}Response.fromDomain({{entityName}})
            
            ResponseEntity.status(HttpStatus.CREATED).body(response)
        } catch (e: ValidationException) {
            throw BadRequestException(e.message ?: "Invalid request data")
        } catch (e: Exception) {
            throw InternalServerErrorException("Failed to create {{entityName}}: ${e.message}")
        }
    }

    /**
     * Get a {{entityName}} by ID.
     * 
     * @param id The {{entityName}} ID
     * @return The {{entityName}} with HTTP 200 status
     */
    @GetMapping("/{id}")
    @Operation(summary = "Get {{entityName}} by ID", description = "Retrieves a {{entityName}} by its unique identifier")
    @ApiResponses(
        value = [
            ApiResponse(responseCode = "200", description = "{{EntityName}} found"),
            ApiResponse(responseCode = "404", description = "{{EntityName}} not found"),
            ApiResponse(responseCode = "500", description = "Internal server error")
        ]
    )
    fun get{{EntityName}}(
        @PathVariable id: String
    ): ResponseEntity<{{EntityName}}Response> {
        return try {
            val query = Get{{EntityName}}Query(id)
            val {{entityName}} = get{{EntityName}}UseCase.execute(query)
            val response = {{EntityName}}Response.fromDomain({{entityName}})
            
            ResponseEntity.ok(response)
        } catch (e: NotFoundException) {
            throw NotFoundException("{{EntityName}} with id $id not found")
        } catch (e: Exception) {
            throw InternalServerErrorException("Failed to retrieve {{entityName}}: ${e.message}")
        }
    }

    /**
     * List all {{entityName}}s with optional pagination.
     * 
     * @param page Page number (default: 0)
     * @param size Page size (default: 10)
     * @return List of {{entityName}}s with HTTP 200 status
     */
    @GetMapping
    @Operation(summary = "List all {{entityName}}s", description = "Retrieves a paginated list of {{entityName}}s")
    @ApiResponses(
        value = [
            ApiResponse(responseCode = "200", description = "{{EntityName}}s retrieved successfully"),
            ApiResponse(responseCode = "500", description = "Internal server error")
        ]
    )
    fun list{{EntityName}}s(
        @RequestParam(defaultValue = "0") page: Int,
        @RequestParam(defaultValue = "10") size: Int
    ): ResponseEntity<List<{{EntityName}}Response>> {
        return try {
            val query = List{{EntityName}}sQuery(page, size)
            val {{entityName}}s = list{{EntityName}}sUseCase.execute(query)
            val responses = {{entityName}}s.map { {{EntityName}}Response.fromDomain(it) }
            
            ResponseEntity.ok(responses)
        } catch (e: Exception) {
            throw InternalServerErrorException("Failed to list {{entityName}}s: ${e.message}")
        }
    }

    /**
     * Update an existing {{entityName}}.
     * 
     * @param id The {{entityName}} ID
     * @param request The {{entityName}} update request
     * @return The updated {{entityName}} with HTTP 200 status
     */
    @PutMapping("/{id}")
    @Operation(summary = "Update {{entityName}}", description = "Updates an existing {{entityName}} with the provided data")
    @ApiResponses(
        value = [
            ApiResponse(responseCode = "200", description = "{{EntityName}} updated successfully"),
            ApiResponse(responseCode = "400", description = "Invalid request data"),
            ApiResponse(responseCode = "404", description = "{{EntityName}} not found"),
            ApiResponse(responseCode = "500", description = "Internal server error")
        ]
    )
    fun update{{EntityName}}(
        @PathVariable id: String,
        @Valid @RequestBody request: Update{{EntityName}}Request
    ): ResponseEntity<{{EntityName}}Response> {
        return try {
            val command = Update{{EntityName}}Command(
                id = id,
                title = request.title,
                description = request.description
                // Add other fields as needed
            )
            
            val {{entityName}} = update{{EntityName}}UseCase.execute(command)
            val response = {{EntityName}}Response.fromDomain({{entityName}})
            
            ResponseEntity.ok(response)
        } catch (e: NotFoundException) {
            throw NotFoundException("{{EntityName}} with id $id not found")
        } catch (e: ValidationException) {
            throw BadRequestException(e.message ?: "Invalid request data")
        } catch (e: Exception) {
            throw InternalServerErrorException("Failed to update {{entityName}}: ${e.message}")
        }
    }

    /**
     * Delete a {{entityName}}.
     * 
     * @param id The {{entityName}} ID
     * @return HTTP 204 No Content status
     */
    @DeleteMapping("/{id}")
    @Operation(summary = "Delete {{entityName}}", description = "Deletes a {{entityName}} by its unique identifier")
    @ApiResponses(
        value = [
            ApiResponse(responseCode = "204", description = "{{EntityName}} deleted successfully"),
            ApiResponse(responseCode = "404", description = "{{EntityName}} not found"),
            ApiResponse(responseCode = "500", description = "Internal server error")
        ]
    )
    fun delete{{EntityName}}(
        @PathVariable id: String
    ): ResponseEntity<Void> {
        return try {
            val command = Delete{{EntityName}}Command(id)
            delete{{EntityName}}UseCase.execute(command)
            
            ResponseEntity.noContent().build()
        } catch (e: NotFoundException) {
            throw NotFoundException("{{EntityName}} with id $id not found")
        } catch (e: Exception) {
            throw InternalServerErrorException("Failed to delete {{entityName}}: ${e.message}")
        }
    }
}

// ============================================================================
// Ktor Alternative Implementation
// ============================================================================

/*
fun Application.configure{{EntityName}}Routes(
    create{{EntityName}}UseCase: Create{{EntityName}}UseCase,
    get{{EntityName}}UseCase: Get{{EntityName}}UseCase,
    update{{EntityName}}UseCase: Update{{EntityName}}UseCase,
    delete{{EntityName}}UseCase: Delete{{EntityName}}UseCase,
    list{{EntityName}}sUseCase: List{{EntityName}}sUseCase
) {
    routing {
        route("/api/v1/{{entity-name}}s") {
            
            // Create {{entityName}}
            post {
                try {
                    val request = call.receive<Create{{EntityName}}Request>()
                    val command = Create{{EntityName}}Command(
                        title = request.title,
                        description = request.description
                    )
                    
                    val {{entityName}} = create{{EntityName}}UseCase.execute(command)
                    val response = {{EntityName}}Response.fromDomain({{entityName}})
                    
                    call.respond(HttpStatusCode.Created, response)
                } catch (e: ValidationException) {
                    call.respond(HttpStatusCode.BadRequest, mapOf("error" to e.message))
                } catch (e: Exception) {
                    call.respond(HttpStatusCode.InternalServerError, mapOf("error" to "Failed to create {{entityName}}"))
                }
            }
            
            // Get {{entityName}} by ID
            get("/{id}") {
                try {
                    val id = call.parameters["id"] ?: throw BadRequestException("Missing id parameter")
                    val query = Get{{EntityName}}Query(id)
                    val {{entityName}} = get{{EntityName}}UseCase.execute(query)
                    val response = {{EntityName}}Response.fromDomain({{entityName}})
                    
                    call.respond(HttpStatusCode.OK, response)
                } catch (e: NotFoundException) {
                    call.respond(HttpStatusCode.NotFound, mapOf("error" to e.message))
                } catch (e: Exception) {
                    call.respond(HttpStatusCode.InternalServerError, mapOf("error" to "Failed to retrieve {{entityName}}"))
                }
            }
            
            // List {{entityName}}s
            get {
                try {
                    val page = call.request.queryParameters["page"]?.toIntOrNull() ?: 0
                    val size = call.request.queryParameters["size"]?.toIntOrNull() ?: 10
                    val query = List{{EntityName}}sQuery(page, size)
                    val {{entityName}}s = list{{EntityName}}sUseCase.execute(query)
                    val responses = {{entityName}}s.map { {{EntityName}}Response.fromDomain(it) }
                    
                    call.respond(HttpStatusCode.OK, responses)
                } catch (e: Exception) {
                    call.respond(HttpStatusCode.InternalServerError, mapOf("error" to "Failed to list {{entityName}}s"))
                }
            }
            
            // Update {{entityName}}
            put("/{id}") {
                try {
                    val id = call.parameters["id"] ?: throw BadRequestException("Missing id parameter")
                    val request = call.receive<Update{{EntityName}}Request>()
                    val command = Update{{EntityName}}Command(
                        id = id,
                        title = request.title,
                        description = request.description
                    )
                    
                    val {{entityName}} = update{{EntityName}}UseCase.execute(command)
                    val response = {{EntityName}}Response.fromDomain({{entityName}})
                    
                    call.respond(HttpStatusCode.OK, response)
                } catch (e: NotFoundException) {
                    call.respond(HttpStatusCode.NotFound, mapOf("error" to e.message))
                } catch (e: ValidationException) {
                    call.respond(HttpStatusCode.BadRequest, mapOf("error" to e.message))
                } catch (e: Exception) {
                    call.respond(HttpStatusCode.InternalServerError, mapOf("error" to "Failed to update {{entityName}}"))
                }
            }
            
            // Delete {{entityName}}
            delete("/{id}") {
                try {
                    val id = call.parameters["id"] ?: throw BadRequestException("Missing id parameter")
                    val command = Delete{{EntityName}}Command(id)
                    delete{{EntityName}}UseCase.execute(command)
                    
                    call.respond(HttpStatusCode.NoContent)
                } catch (e: NotFoundException) {
                    call.respond(HttpStatusCode.NotFound, mapOf("error" to e.message))
                } catch (e: Exception) {
                    call.respond(HttpStatusCode.InternalServerError, mapOf("error" to "Failed to delete {{entityName}}"))
                }
            }
        }
    }
}
*/

// ============================================================================
// Exception Classes (if not defined elsewhere)
// ============================================================================

class ValidationException(message: String) : RuntimeException(message)
class NotFoundException(message: String) : RuntimeException(message)
class BadRequestException(message: String) : RuntimeException(message)
class InternalServerErrorException(message: String) : RuntimeException(message)
