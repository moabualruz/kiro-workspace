package com.example

import org.junit.jupiter.api.Test
import org.springframework.modulith.core.ApplicationModules
import org.springframework.modulith.docs.Documenter

/**
 * Tests for Spring Modulith module structure and boundaries.
 * Verifies that modules are properly isolated and follow architectural rules.
 */
class ModulithTests {

    private val modules = ApplicationModules.of(Application::class.java)

    @Test
    fun `verify module structure`() {
        // Verify that all modules are properly detected
        modules.verify()
    }

    @Test
    fun `generate module documentation`() {
        // Generate documentation for the module structure
        Documenter(modules)
            .writeDocumentation()
            .writeIndividualModulesAsPlantUml()
    }

    @Test
    fun `verify no cyclic dependencies`() {
        // Ensure there are no cyclic dependencies between modules
        modules.verify()
    }
}
