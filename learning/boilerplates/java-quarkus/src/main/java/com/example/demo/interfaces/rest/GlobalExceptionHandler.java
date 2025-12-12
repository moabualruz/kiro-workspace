package com.example.demo.interfaces.rest;

import com.example.demo.application.usecase.TaskNotFoundException;
import jakarta.ws.rs.core.Response;
import jakarta.ws.rs.ext.ExceptionMapper;
import jakarta.ws.rs.ext.Provider;

import java.util.Map;

/**
 * Global exception handler for REST resources.
 * Maps exceptions to appropriate HTTP responses.
 */
@Provider
public class GlobalExceptionHandler implements ExceptionMapper<Exception> {

    @Override
    public Response toResponse(Exception exception) {
        if (exception instanceof TaskNotFoundException) {
            return handleTaskNotFoundException((TaskNotFoundException) exception);
        }
        
        if (exception instanceof IllegalArgumentException) {
            return handleIllegalArgumentException((IllegalArgumentException) exception);
        }
        
        if (exception instanceof IllegalStateException) {
            return handleIllegalStateException((IllegalStateException) exception);
        }
        
        return handleGenericException(exception);
    }

    private Response handleTaskNotFoundException(TaskNotFoundException ex) {
        ErrorResponse error = new ErrorResponse(
            "NOT_FOUND",
            ex.getMessage()
        );
        return Response.status(Response.Status.NOT_FOUND).entity(error).build();
    }

    private Response handleIllegalArgumentException(IllegalArgumentException ex) {
        ErrorResponse error = new ErrorResponse(
            "BAD_REQUEST",
            ex.getMessage()
        );
        return Response.status(Response.Status.BAD_REQUEST).entity(error).build();
    }

    private Response handleIllegalStateException(IllegalStateException ex) {
        ErrorResponse error = new ErrorResponse(
            "CONFLICT",
            ex.getMessage()
        );
        return Response.status(Response.Status.CONFLICT).entity(error).build();
    }

    private Response handleGenericException(Exception ex) {
        ErrorResponse error = new ErrorResponse(
            "INTERNAL_SERVER_ERROR",
            "An unexpected error occurred"
        );
        return Response.status(Response.Status.INTERNAL_SERVER_ERROR).entity(error).build();
    }

    /**
     * Error response structure.
     */
    public record ErrorResponse(String code, String message) {
    }
}
