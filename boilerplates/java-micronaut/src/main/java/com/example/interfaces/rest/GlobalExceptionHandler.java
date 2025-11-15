package com.example.interfaces.rest;

import com.example.application.usecase.TaskNotFoundException;
import io.micronaut.context.annotation.Requires;
import io.micronaut.http.HttpRequest;
import io.micronaut.http.HttpResponse;
import io.micronaut.http.HttpStatus;
import io.micronaut.http.annotation.Produces;
import io.micronaut.http.server.exceptions.ExceptionHandler;
import io.micronaut.serde.annotation.Serdeable;
import jakarta.inject.Singleton;

/**
 * Global exception handler for REST controllers.
 * Maps exceptions to appropriate HTTP responses.
 */
@Produces
@Singleton
@Requires(classes = {TaskNotFoundException.class, ExceptionHandler.class})
public class GlobalExceptionHandler implements ExceptionHandler<Exception, HttpResponse<ErrorResponse>> {

    @Override
    public HttpResponse<ErrorResponse> handle(HttpRequest request, Exception exception) {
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

    private HttpResponse<ErrorResponse> handleTaskNotFoundException(TaskNotFoundException ex) {
        ErrorResponse error = new ErrorResponse(
            "NOT_FOUND",
            ex.getMessage()
        );
        return HttpResponse.status(HttpStatus.NOT_FOUND).body(error);
    }

    private HttpResponse<ErrorResponse> handleIllegalArgumentException(IllegalArgumentException ex) {
        ErrorResponse error = new ErrorResponse(
            "BAD_REQUEST",
            ex.getMessage()
        );
        return HttpResponse.status(HttpStatus.BAD_REQUEST).body(error);
    }

    private HttpResponse<ErrorResponse> handleIllegalStateException(IllegalStateException ex) {
        ErrorResponse error = new ErrorResponse(
            "CONFLICT",
            ex.getMessage()
        );
        return HttpResponse.status(HttpStatus.CONFLICT).body(error);
    }

    private HttpResponse<ErrorResponse> handleGenericException(Exception ex) {
        ErrorResponse error = new ErrorResponse(
            "INTERNAL_SERVER_ERROR",
            "An unexpected error occurred"
        );
        return HttpResponse.serverError(error);
    }

    /**
     * Error response structure.
     */
    @Serdeable
    public record ErrorResponse(String code, String message) {
    }
}
