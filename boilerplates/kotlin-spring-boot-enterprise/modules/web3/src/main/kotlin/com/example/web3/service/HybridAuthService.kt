package com.example.web3.service

import org.slf4j.LoggerFactory
import org.springframework.beans.factory.annotation.Value
import org.springframework.stereotype.Service
import java.time.Instant
import java.util.*

/**
 * Hybrid Authentication Service supporting both Web2 (email/password) and Web3 (wallet) authentication
 * 
 * Modes:
 * - WEB2: Only email/password authentication
 * - WEB3: Only wallet signature authentication (SIWE)
 * - HYBRID: Both methods supported
 */
@Service
class HybridAuthService(
    private val web3Service: Web3Service,
    
    @Value("\${app.web3-mode:web2}")
    private val web3Mode: String
) {
    private val logger = LoggerFactory.getLogger(javaClass)
    
    /**
     * Authenticate user based on mode and request type
     */
    fun authenticate(request: AuthRequest): AuthResponse {
        return when (web3Mode.lowercase()) {
            "web2" -> {
                // Web2 mode: only email/password
                if (request.type != AuthType.EMAIL_PASSWORD) {
                    throw IllegalArgumentException("Only email/password authentication supported in Web2 mode")
                }
                authenticateWeb2(request)
            }
            "web3" -> {
                // Web3 mode: only wallet signature
                if (request.type != AuthType.WALLET_SIGNATURE) {
                    throw IllegalArgumentException("Only wallet signature authentication supported in Web3 mode")
                }
                authenticateWeb3(request)
            }
            "hybrid" -> {
                // Hybrid mode: both methods
                when (request.type) {
                    AuthType.EMAIL_PASSWORD -> authenticateWeb2(request)
                    AuthType.WALLET_SIGNATURE -> authenticateWeb3(request)
                }
            }
            else -> throw IllegalStateException("Invalid web3-mode: $web3Mode")
        }
    }
    
    /**
     * Web2 authentication (email/password)
     * In production, this would verify against a database
     */
    private fun authenticateWeb2(request: AuthRequest): AuthResponse {
        logger.info("Authenticating user with email/password")
        
        // TODO: Implement actual email/password verification
        // This is a placeholder - in production, verify against database with Argon2
        if (request.email.isNullOrBlank() || request.password.isNullOrBlank()) {
            throw IllegalArgumentException("Email and password required")
        }
        
        return AuthResponse(
            userId = UUID.randomUUID().toString(),
            email = request.email,
            walletAddress = null,
            authType = AuthType.EMAIL_PASSWORD,
            issuedAt = Instant.now(),
            expiresAt = Instant.now().plusSeconds(86400) // 24 hours
        )
    }
    
    /**
     * Web3 authentication (wallet signature - SIWE)
     */
    private fun authenticateWeb3(request: AuthRequest): AuthResponse {
        logger.info("Authenticating user with wallet signature")
        
        // Validate required fields
        if (request.walletAddress.isNullOrBlank() || request.signature.isNullOrBlank() || request.message.isNullOrBlank()) {
            throw IllegalArgumentException("Wallet address, signature, and message required")
        }
        
        // Verify wallet address format
        if (!web3Service.isValidAddress(request.walletAddress)) {
            throw IllegalArgumentException("Invalid wallet address format")
        }
        
        // Verify signature
        if (!web3Service.verifyWalletSignature(request.walletAddress, request.signature, request.message)) {
            throw IllegalArgumentException("Invalid signature")
        }
        
        // Verify message contains expected nonce (in production)
        // TODO: Verify nonce matches what was issued to prevent replay attacks
        
        val checksumAddress = web3Service.toChecksumAddress(request.walletAddress)
        
        return AuthResponse(
            userId = checksumAddress, // Use wallet address as user ID
            email = null,
            walletAddress = checksumAddress,
            authType = AuthType.WALLET_SIGNATURE,
            issuedAt = Instant.now(),
            expiresAt = Instant.now().plusSeconds(86400) // 24 hours
        )
    }
    
    /**
     * Generate a nonce for SIWE authentication
     * This nonce should be stored temporarily and verified during authentication
     */
    fun generateNonce(): String {
        return UUID.randomUUID().toString()
    }
    
    /**
     * Create SIWE message for user to sign
     * 
     * @param walletAddress User's wallet address
     * @param nonce Unique nonce for this authentication attempt
     * @param domain Application domain
     * @param chainId Blockchain chain ID
     * @return Message to be signed by user
     */
    fun createSIWEMessage(
        walletAddress: String,
        nonce: String,
        domain: String = "example.com",
        chainId: Long = 1L
    ): String {
        val checksumAddress = web3Service.toChecksumAddress(walletAddress)
        val issuedAt = Instant.now()
        val expiresAt = issuedAt.plusSeconds(600) // 10 minutes
        
        return """
            $domain wants you to sign in with your Ethereum account:
            $checksumAddress
            
            Sign in with Ethereum to the app.
            
            URI: https://$domain
            Version: 1
            Chain ID: $chainId
            Nonce: $nonce
            Issued At: $issuedAt
            Expiration Time: $expiresAt
        """.trimIndent()
    }
    
    /**
     * Get current authentication mode
     */
    fun getAuthMode(): String = web3Mode.lowercase()
    
    /**
     * Check if Web2 authentication is enabled
     */
    fun isWeb2Enabled(): Boolean = web3Mode.lowercase() in listOf("web2", "hybrid")
    
    /**
     * Check if Web3 authentication is enabled
     */
    fun isWeb3Enabled(): Boolean = web3Mode.lowercase() in listOf("web3", "hybrid")
}

enum class AuthType {
    EMAIL_PASSWORD,
    WALLET_SIGNATURE
}

data class AuthRequest(
    val type: AuthType,
    // Web2 fields
    val email: String? = null,
    val password: String? = null,
    // Web3 fields
    val walletAddress: String? = null,
    val signature: String? = null,
    val message: String? = null
)

data class AuthResponse(
    val userId: String,
    val email: String?,
    val walletAddress: String?,
    val authType: AuthType,
    val issuedAt: Instant,
    val expiresAt: Instant
)
