package {{package}}.interfaces.http;

// Spring Boot imports
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;
import org.springframework.validation.annotation.Validated;
import javax.validation.Valid;
import io.swagger.v3.oas.annotations.Operation;
import io.swagger.v3.oas.annotations.responses.ApiResponse;
import io.swagger.v3.oas.annotations.responses.ApiResponses;
import io.swagger.v3.oas.annotations.tags.Tag;
import io.swagger.v3.oas.annotations.Parameter;

// Quarkus imports (alternative)
// import javax.ws.rs.*;
// import javax.ws.rs.core.MediaType;
// import javax.ws.rs.core.Response;
// import org.eclipse.microprofile.openapi.annotations.Operation;

// Micronaut imports (alternative)
// import io.micronaut.http.HttpResponse;
// import io.micronaut.http.annotation.*;

import {{package}}.application.usecase.*;
import {{package}}.application.command.*;
import {{package}}.application.query.*;
import {{package}}.interfaces.http.dto.*;
import {{package}}.domain.exception.*;

import java.util.List;
import java.util.stream.Collectors;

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
public class {{EntityName}}Controller {

    private final Create{{EntityName}}UseCase create{{EntityName}}UseCase;
    private final Get{{EntityName}}UseCase get{{EntityName}}UseCase;
    private final Update{{EntityName}}UseCase update{{EntityName}}UseCase;
    private final Delete{{EntityName}}UseCase delete{{EntityName}}UseCase;
    private final List{{EntityName}}sUseCase list{{EntityName}}sUseCase;

    public {{EntityName}}Controller(
            Create{{EntityName}}UseCase create{{EntityName}}UseCase,
            Get{{EntityName}}UseCase get{{EntityName}}UseCase,
            Update{{EntityName}}UseCase update{{EntityName}}UseCase,
            Delete{{EntityName}}UseCase delete{{EntityName}}UseCase,
            List{{EntityName}}sUseCase list{{EntityName}}sUseCase) {
        this.create{{EntityName}}UseCase = create{{EntityName}}UseCase;
        this.get{{EntityName}}UseCase = get{{EntityName}}UseCase;
        this.update{{EntityName}}UseCase = update{{EntityName}}UseCase;
        this.delete{{EntityName}}UseCase = delete{{EntityName}}UseCase;
        this.list{{EntityName}}sUseCase = list{{EntityName}}sUseCase;
    }

    /**
     * Create a new {{entityName}}.
     * 
     * @param request The {{entityName}} creation request
     * @return The created {{entityName}} with HTTP 201 status
     */
    @PostMapping
    @Operation(summary = "Create a new {{entityName}}", description = "Creates a new {{entityName}} with the provided data")
    @ApiResponses(value = {
        @ApiResponse(responseCode = "201", description = "{{EntityName}} created successfully"),
        @ApiResponse(responseCode = "400", description = "Invalid request data"),
        @ApiResponse(responseCode = "500", description = "Internal server error")
    })
    public ResponseEntity<{{EntityName}}Response> create{{EntityName}}(
            @Valid @RequestBody Create{{EntityName}}Request request) {
        try {
            Create{{EntityName}}Command command = new Create{{EntityName}}Command(
                request.getTitle(),
                request.getDescription()
                // Add other fields as needed
            );

            var {{entityName}} = create{{EntityName}}UseCase.execute(command);
            var response = {{EntityName}}Response.fromDomain({{entityName}});

            return ResponseEntity.status(HttpStatus.CREATED).body(response);
        } catch (ValidationException e) {
            throw new BadRequestException(e.getMessage());
        } catch (Exception e) {
            throw new InternalServerErrorException("Failed to create {{entityName}}: " + e.getMessage());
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
    @ApiResponses(value = {
        @ApiResponse(responseCode = "200", description = "{{EntityName}} found"),
        @ApiResponse(responseCode = "404", description = "{{EntityName}} not found"),
        @ApiResponse(responseCode = "500", description = "Internal server error")
    })
    public ResponseEntity<{{EntityName}}Response> get{{EntityName}}(
            @Parameter(description = "{{EntityName}} ID") @PathVariable String id) {
        try {
            Get{{EntityName}}Query query = new Get{{EntityName}}Query(id);
            var {{entityName}} = get{{EntityName}}UseCase.execute(query);
            var response = {{EntityName}}Response.fromDomain({{entityName}});

            return ResponseEntity.ok(response);
        } catch (NotFoundException e) {
            throw new NotFoundException("{{EntityName}} with id " + id + " not found");
        } catch (Exception e) {
            throw new InternalServerErrorException("Failed to retrieve {{entityName}}: " + e.getMessage());
        }
    }

    /**
     * List all {{entityName}}s with optional pagination.
     * 
     * @param page Page number (default: 1)
     * @param limit Page size (default: 10)
     * @return List of {{entityName}}s with HTTP 200 status
     */
    @GetMapping
    @Operation(summary = "List all {{entityName}}s", description = "Retrieves a paginated list of {{entityName}}s")
    @ApiResponses(value = {
        @ApiResponse(responseCode = "200", description = "{{EntityName}}s retrieved successfully"),
        @ApiResponse(responseCode = "500", description = "Internal server error")
    })
    public ResponseEntity<List<{{EntityName}}Response>> list{{EntityName}}s(
            @Parameter(description = "Page number") @RequestParam(defaultValue = "1") int page,
            @Parameter(description = "Items per page") @RequestParam(defaultValue = "10") int limit) {
        try {
            List{{EntityName}}sQuery query = new List{{EntityName}}sQuery(page, limit);
            var {{entityName}}s = list{{EntityName}}sUseCase.execute(query);
            var responses = {{entityName}}s.stream()
                .map({{EntityName}}Response::fromDomain)
                .collect(Collectors.toList());

            return ResponseEntity.ok(responses);
        } catch (Exception e) {
            throw new InternalServerErrorException("Failed to list {{entityName}}s: " + e.getMessage());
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
    @ApiResponses(value = {
        @ApiResponse(responseCode = "200", description = "{{EntityName}} updated successfully"),
        @ApiResponse(responseCode = "400", description = "Invalid request data"),
        @ApiResponse(responseCode = "404", description = "{{EntityName}} not found"),
        @ApiResponse(responseCode = "500", description = "Internal server error")
    })
    public ResponseEntity<{{EntityName}}Response> update{{EntityName}}(
            @Parameter(description = "{{EntityName}} ID") @PathVariable String id,
            @Valid @RequestBody Update{{EntityName}}Request request) {
        try {
            Update{{EntityName}}Command command = new Update{{EntityName}}Command(
                id,
                request.getTitle(),
                request.getDescription()
                // Add other fields as needed
            );

            var {{entityName}} = update{{EntityName}}UseCase.execute(command);
            var response = {{EntityName}}Response.fromDomain({{entityName}});

            return ResponseEntity.ok(response);
        } catch (NotFoundException e) {
            throw new NotFoundException("{{EntityName}} with id " + id + " not found");
        } catch (ValidationException e) {
            throw new BadRequestException(e.getMessage());
        } catch (Exception e) {
            throw new InternalServerErrorException("Failed to update {{entityName}}: " + e.getMessage());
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
    @ApiResponses(value = {
        @ApiResponse(responseCode = "204", description = "{{EntityName}} deleted successfully"),
        @ApiResponse(responseCode = "404", description = "{{EntityName}} not found"),
        @ApiResponse(responseCode = "500", description = "Internal server error")
    })
    public ResponseEntity<Void> delete{{EntityName}}(
            @Parameter(description = "{{EntityName}} ID") @PathVariable String id) {
        try {
            Delete{{EntityName}}Command command = new Delete{{EntityName}}Command(id);
            delete{{EntityName}}UseCase.execute(command);

            return ResponseEntity.noContent().build();
        } catch (NotFoundException e) {
            throw new NotFoundException("{{EntityName}} with id " + id + " not found");
        } catch (Exception e) {
            throw new InternalServerErrorException("Failed to delete {{entityName}}: " + e.getMessage());
        }
    }
}

// ============================================================================
// Quarkus Alternative Implementation
// ============================================================================

/*
import javax.ws.rs.*;
import javax.ws.rs.core.MediaType;
import javax.ws.rs.core.Response;

@Path("/api/v1/{{entity-name}}s")
@Produces(MediaType.APPLICATION_JSON)
@Consumes(MediaType.APPLICATION_JSON)
public class {{EntityName}}Resource {

    private final Create{{EntityName}}UseCase create{{EntityName}}UseCase;
    private final Get{{EntityName}}UseCase get{{EntityName}}UseCase;
    private final Update{{EntityName}}UseCase update{{EntityName}}UseCase;
    private final Delete{{EntityName}}UseCase delete{{EntityName}}UseCase;
    private final List{{EntityName}}sUseCase list{{EntityName}}sUseCase;

    public {{EntityName}}Resource(
            Create{{EntityName}}UseCase create{{EntityName}}UseCase,
            Get{{EntityName}}UseCase get{{EntityName}}UseCase,
            Update{{EntityName}}UseCase update{{EntityName}}UseCase,
            Delete{{EntityName}}UseCase delete{{EntityName}}UseCase,
            List{{EntityName}}sUseCase list{{EntityName}}sUseCase) {
        this.create{{EntityName}}UseCase = create{{EntityName}}UseCase;
        this.get{{EntityName}}UseCase = get{{EntityName}}UseCase;
        this.update{{EntityName}}UseCase = update{{EntityName}}UseCase;
        this.delete{{EntityName}}UseCase = delete{{EntityName}}UseCase;
        this.list{{EntityName}}sUseCase = list{{EntityName}}sUseCase;
    }

    @POST
    public Response create{{EntityName}}(Create{{EntityName}}Request request) {
        try {
            Create{{EntityName}}Command command = new Create{{EntityName}}Command(
                request.getTitle(),
                request.getDescription()
            );

            var {{entityName}} = create{{EntityName}}UseCase.execute(command);
            var response = {{EntityName}}Response.fromDomain({{entityName}});

            return Response.status(Response.Status.CREATED).entity(response).build();
        } catch (ValidationException e) {
            return Response.status(Response.Status.BAD_REQUEST)
                .entity(Map.of("error", e.getMessage()))
                .build();
        } catch (Exception e) {
            return Response.status(Response.Status.INTERNAL_SERVER_ERROR)
                .entity(Map.of("error", "Failed to create {{entityName}}"))
                .build();
        }
    }

    @GET
    @Path("/{id}")
    public Response get{{EntityName}}(@PathParam("id") String id) {
        try {
            Get{{EntityName}}Query query = new Get{{EntityName}}Query(id);
            var {{entityName}} = get{{EntityName}}UseCase.execute(query);
            var response = {{EntityName}}Response.fromDomain({{entityName}});

            return Response.ok(response).build();
        } catch (NotFoundException e) {
            return Response.status(Response.Status.NOT_FOUND)
                .entity(Map.of("error", "{{EntityName}} not found"))
                .build();
        } catch (Exception e) {
            return Response.status(Response.Status.INTERNAL_SERVER_ERROR)
                .entity(Map.of("error", "Failed to retrieve {{entityName}}"))
                .build();
        }
    }

    // Similar implementations for list, update, and delete...
}
*/

// ============================================================================
// Exception Classes (if not defined elsewhere)
// ============================================================================

class ValidationException extends RuntimeException {
    public ValidationException(String message) {
        super(message);
    }
}

class NotFoundException extends RuntimeException {
    public NotFoundException(String message) {
        super(message);
    }
}

class BadRequestException extends RuntimeException {
    public BadRequestException(String message) {
        super(message);
    }
}

class InternalServerErrorException extends RuntimeException {
    public InternalServerErrorException(String message) {
        super(message);
    }
}
