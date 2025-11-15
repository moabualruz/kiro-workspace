package com.example.demo.interfaces.rest;

import io.quarkus.test.junit.QuarkusTest;
import io.restassured.http.ContentType;
import org.junit.jupiter.api.Test;

import static io.restassured.RestAssured.given;
import static org.hamcrest.CoreMatchers.*;

/**
 * Integration tests for TaskResource.
 */
@QuarkusTest
class TaskResourceTest {

    @Test
    void shouldCreateTask() {
        CreateTaskRequest request = new CreateTaskRequest(
            "Test Task",
            "Test Description"
        );

        given()
            .contentType(ContentType.JSON)
            .body(request)
        .when()
            .post("/api/tasks")
        .then()
            .statusCode(201)
            .body("title", equalTo("Test Task"))
            .body("description", equalTo("Test Description"))
            .body("completed", equalTo(false))
            .body("id", notNullValue());
    }

    @Test
    void shouldListTasks() {
        given()
        .when()
            .get("/api/tasks")
        .then()
            .statusCode(200)
            .body("$", notNullValue());
    }

    @Test
    void shouldReturnNotFoundForNonExistentTask() {
        given()
        .when()
            .get("/api/tasks/00000000-0000-0000-0000-000000000000")
        .then()
            .statusCode(404);
    }
}
