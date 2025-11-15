package com.example.demo.domain.model.valueobject;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

/**
 * Unit tests for TaskTitle value object.
 */
class TaskTitleTest {

    @Test
    void shouldCreateValidTitle() {
        // When
        TaskTitle title = TaskTitle.of("Valid Title");

        // Then
        assertNotNull(title);
        assertEquals("Valid Title", title.getValue());
    }

    @Test
    void shouldTrimWhitespace() {
        // When
        TaskTitle title = TaskTitle.of("  Title with spaces  ");

        // Then
        assertEquals("Title with spaces", title.getValue());
    }

    @Test
    void shouldThrowExceptionForNullTitle() {
        // When & Then
        assertThrows(IllegalArgumentException.class, () -> TaskTitle.of(null));
    }

    @Test
    void shouldThrowExceptionForEmptyTitle() {
        // When & Then
        assertThrows(IllegalArgumentException.class, () -> TaskTitle.of(""));
        assertThrows(IllegalArgumentException.class, () -> TaskTitle.of("   "));
    }

    @Test
    void shouldThrowExceptionForTooLongTitle() {
        // Given
        String longTitle = "a".repeat(201);

        // When & Then
        assertThrows(IllegalArgumentException.class, () -> TaskTitle.of(longTitle));
    }

    @Test
    void shouldBeEqualWhenValuesAreEqual() {
        // Given
        TaskTitle title1 = TaskTitle.of("Same Title");
        TaskTitle title2 = TaskTitle.of("Same Title");

        // Then
        assertEquals(title1, title2);
        assertEquals(title1.hashCode(), title2.hashCode());
    }
}
