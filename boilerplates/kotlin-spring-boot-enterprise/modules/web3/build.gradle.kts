plugins {
    kotlin("jvm")
    kotlin("plugin.spring")
}

dependencies {
    implementation(project(":modules:shared"))
    
    // Spring Boot
    implementation("org.springframework.boot:spring-boot-starter-web")
    implementation("org.springframework.boot:spring-boot-starter-security")
    implementation("org.springframework.boot:spring-boot-starter-validation")
    
    // Web3j - Ethereum/EVM blockchain interaction
    implementation("org.web3j:core:4.12.0")
    implementation("org.web3j:crypto:4.12.0")
    implementation("org.web3j:abi:4.12.0")
    
    // SIWE (Sign-In with Ethereum) - EIP-4361 standard
    implementation("org.web3j:siwe:1.0.0")
    
    // Bouncy Castle for cryptographic operations
    implementation("org.bouncycastle:bcprov-jdk15on:1.70")
    
    // IPFS client (optional, for decentralized storage)
    compileOnly("io.ipfs:java-ipfs-http-client:1.3.3")
    
    // Logging
    implementation("org.slf4j:slf4j-api")
    
    // Testing
    testImplementation("org.springframework.boot:spring-boot-starter-test")
    testImplementation("org.testcontainers:testcontainers:1.20.4")
    testImplementation("org.testcontainers:junit-jupiter:1.20.4")
}
