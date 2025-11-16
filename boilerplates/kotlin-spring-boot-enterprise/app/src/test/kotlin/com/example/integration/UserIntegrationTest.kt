package com.example.integration

import com.example.Application
import com.example.shared.tenant.TenantContext
import org.junit.jupiter.api.Test
import org.springframework.beans.factory.annotation.Autowired
import org.springframework.boot.test.autoconfigure.web.servlet.AutoConfigureMockMvc
import org.springframework.boot.test.context.SpringBootTest
import org.springframework.http.MediaType
import org.springframework.test.context.DynamicPropertyRegistry
import org.springframework.test.context.DynamicPropertySource
import org.springframework.test.web.servlet.MockMvc
import org.springframework.test.web.servlet.request.MockMvcRequestBuilders.get
import org.springframework.test.web.servlet.request.MockMvcRequestBuilders.post
import org.springframework.test.web.servlet.result.MockMvcResultMatchers.jsonPath
import org.springframework.test.web.servlet.result.MockMvcResultMatchers.status
import org.testcontainers.containers.PostgreSQLContainer
import org.testcontainers.junit.jupiter.Container
import org.testcontainers.junit.jupiter.Testcontainers

/**
 * Integration test for User API using Testcontainers.
 * Runs in monolith mode for faster test execution.
 */
@SpringBootTest(classes = [Application::class])
@AutoConfigureMockMvc
@Testcontainers
class UserIntegrationTest {

    @Autowired
    private lateinit var mockMvc: MockMvc

    companion object {
        @Container
        val postgres = PostgreSQLContainer<Nothing>("postgres:16-alpine").apply {
            withDatabaseName("test_db")
            withUsername("test")
            withPassword("test")
        }

        @JvmStatic
        @DynamicPropertySource
        fun properties(registry: DynamicPropertyRegistry) {
            registry.add("spring.datasource.url", postgres::getJdbcUrl)
            registry.add("spring.datasource.username", postgres::getUsername)
            registry.add("spring.datasource.password", postgres::getPassword)
            registry.add("app.deployment-mode") { "monolith" }
            registry.add("app.event-bus") { "spring-events" }
        }
    }

    @Test
    fun `should create user via REST API`() {
        val createUserJson = """
            {
                "email": "test@example.com",
                "password": "SecurePassword123!",
                "roles": ["USER"]
            }
        """.trimIndent()

        mockMvc.perform(
            post("/api/v1/users")
                .header("X-Tenant-ID", "test-tenant")
                .contentType(MediaType.APPLICATION_JSON)
                .content(createUserJson)
        )
            .andExpect(status().isCreated)
            .andExpect(jsonPath("$.email").value("test@example.com"))
            .andExpect(jsonPath("$.roles[0]").value("USER"))
    }

    @Test
    fun `should list users for tenant`() {
        mockMvc.perform(
            get("/api/v1/users")
                .header("X-Tenant-ID", "test-tenant")
        )
            .andExpect(status().isOk)
            .andExpect(jsonPath("$").isArray)
    }
}
