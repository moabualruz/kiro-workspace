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
    implementation("org.springframework.boot:spring-boot-starter-validation")
    
    // GraphQL
    implementation("org.springframework.boot:spring-boot-starter-graphql")
    
    // Kafka (optional, for microservices mode)
    compileOnly("org.springframework.kafka:spring-kafka")
}
