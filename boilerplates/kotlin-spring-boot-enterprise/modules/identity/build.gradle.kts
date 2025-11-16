plugins {
    kotlin("jvm")
    kotlin("plugin.spring")
    kotlin("plugin.jpa")
}

dependencies {
    implementation(project(":modules:shared"))
    
    // Spring Boot
    implementation("org.springframework.boot:spring-boot-starter-web")
    implementation("org.springframework.boot:spring-boot-starter-data-jpa")
    implementation("org.springframework.boot:spring-boot-starter-security")
    implementation("org.springframework.boot:spring-boot-starter-validation")
    
    // GraphQL
    implementation("org.springframework.boot:spring-boot-starter-graphql")
    
    // JWT
    implementation("io.jsonwebtoken:jjwt-api:0.12.6")
    runtimeOnly("io.jsonwebtoken:jjwt-impl:0.12.6")
    runtimeOnly("io.jsonwebtoken:jjwt-jackson:0.12.6")
    
    // Argon2 password hashing
    implementation("de.mkammerer:argon2-jvm:2.11")
    
    // WebAuthn (optional)
    compileOnly("com.webauthn4j:webauthn4j-core:0.25.1.RELEASE")
    compileOnly("com.webauthn4j:webauthn4j-spring-security-core:0.25.1.RELEASE")
}
