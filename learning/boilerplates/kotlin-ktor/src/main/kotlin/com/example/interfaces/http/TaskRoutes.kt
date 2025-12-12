package com.example.interfaces.http

import com.example.application.dto.CreateTaskRequest
import com.example.application.usecases.*
import io.ktor.http.*
import io.ktor.server.application.*
import io.ktor.server.request.*
import io.ktor.server.response.*
import io.ktor.server.routing.*
import org.koin.ktor.ext.inject

/**
 * HTTP routes for task management.
 * Primary adapter that exposes use cases through REST API.
 */
fun Route.taskRoutes() {
    val createTaskUseCase: CreateTaskUseCase by inject()
    val getTaskUseCase: GetTaskUseCase by inject()
    val listTasksUseCase: ListTasksUseCase by inject()
    val completeTaskUseCase: CompleteTaskUseCase by inject()
    val deleteTaskUseCase: DeleteTaskUseCase by inject()
    
    route("/tasks") {
        // Create a new task
        post {
            try {
                val request = call.receive<CreateTaskRequest>()
                val response = createTaskUseCase.execute(request)
                call.respond(HttpStatusCode.Created, response)
            } catch (e: IllegalArgumentException) {
                call.respond(HttpStatusCode.BadRequest, mapOf("error" to e.message))
            }
        }
        
        // Get all tasks
        get {
            val tasks = listTasksUseCase.execute()
            call.respond(HttpStatusCode.OK, tasks)
        }
        
        // Get task by ID
        get("/{id}") {
            val id = call.parameters["id"] ?: return@get call.respond(
                HttpStatusCode.BadRequest,
                mapOf("error" to "Missing task ID")
            )
            
            try {
                val task = getTaskUseCase.execute(id)
                if (task != null) {
                    call.respond(HttpStatusCode.OK, task)
                } else {
                    call.respond(HttpStatusCode.NotFound, mapOf("error" to "Task not found"))
                }
            } catch (e: IllegalArgumentException) {
                call.respond(HttpStatusCode.BadRequest, mapOf("error" to e.message))
            }
        }
        
        // Complete a task
        put("/{id}/complete") {
            val id = call.parameters["id"] ?: return@put call.respond(
                HttpStatusCode.BadRequest,
                mapOf("error" to "Missing task ID")
            )
            
            try {
                val task = completeTaskUseCase.execute(id)
                if (task != null) {
                    call.respond(HttpStatusCode.OK, task)
                } else {
                    call.respond(HttpStatusCode.NotFound, mapOf("error" to "Task not found"))
                }
            } catch (e: IllegalArgumentException) {
                call.respond(HttpStatusCode.BadRequest, mapOf("error" to e.message))
            } catch (e: IllegalStateException) {
                call.respond(HttpStatusCode.Conflict, mapOf("error" to e.message))
            }
        }
        
        // Delete a task
        delete("/{id}") {
            val id = call.parameters["id"] ?: return@delete call.respond(
                HttpStatusCode.BadRequest,
                mapOf("error" to "Missing task ID")
            )
            
            try {
                val deleted = deleteTaskUseCase.execute(id)
                if (deleted) {
                    call.respond(HttpStatusCode.NoContent)
                } else {
                    call.respond(HttpStatusCode.NotFound, mapOf("error" to "Task not found"))
                }
            } catch (e: IllegalArgumentException) {
                call.respond(HttpStatusCode.BadRequest, mapOf("error" to e.message))
            }
        }
    }
}
