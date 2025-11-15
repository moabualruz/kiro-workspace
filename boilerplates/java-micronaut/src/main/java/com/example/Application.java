package com.example;

import io.micronaut.runtime.Micronaut;

/**
 * Main application entry point.
 * Micronaut will scan for components in this package and sub-packages.
 */
public class Application {

    public static void main(String[] args) {
        Micronaut.run(Application.class, args);
    }
}
