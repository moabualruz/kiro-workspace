# Web3 Integration Examples

This document provides practical examples of using the Web3 module in your application.

## Table of Contents

1. [Authentication Examples](#authentication-examples)
2. [Wallet Operations](#wallet-operations)
3. [Smart Contract Interaction](#smart-contract-interaction)
4. [Multi-Chain Support](#multi-chain-support)
5. [Error Handling](#error-handling)
6. [Testing](#testing)

## Authentication Examples

### Example 1: SIWE Authentication Flow

```kotlin
@RestController
@RequestMapping("/api/auth")
class AuthController(
    private val hybridAuthService: HybridAuthService
) {
    
    /**
     * Step 1: Generate nonce for SIWE
     */
    @PostMapping("/web3/nonce")
    fun generateNonce(): ResponseEntity<Map<String, String>> {
        val nonce = hybridAuthService.generateNonce()
        // TODO: Store nonce in Redis with expiration (5-10 minutes)
        return ResponseEntity.ok(mapOf("nonce" to nonce))
    }
    
    /**
     * Step 2: Create SIWE message for user to sign
     */
    @PostMapping("/web3/message")
    fun createMessage(
        @RequestParam walletAddress: String,
        @RequestParam nonce: String
    ): ResponseEntity<Map<String, String>> {
        val message = hybridAuthService.createSIWEMessage(
            walletAddress = walletAddress,
            nonce = nonce,
            domain = "example.com",
            chainId = 1L
        )
        return ResponseEntity.ok(mapOf("message" to message))
    }
    
    /**
     * Step 3: Verify signature and authenticate
     */
    @PostMapping("/web3/verify")
    fun verifySignature(
        @RequestBody request: SignatureVerificationRequest
    ): ResponseEntity<AuthToken> {
        try {
            // TODO: Verify nonce from Redis
            
            val authResponse = hybridAuthService.authenticate(
                AuthRequest(
                    type = AuthType.WALLET_SIGNATURE,
                    walletAddress = request.walletAddress,
                    signature = request.signature,
                    message = request.message
                )
            )
            
            // TODO: Create JWT token with wallet address
            val token = createJWT(authResponse.userId)
            
            return ResponseEntity.ok(AuthToken(token))
        } catch (e: Exception) {
            return ResponseEntity.status(HttpStatus.UNAUTHORIZED).build()
        }
    }
}

data class SignatureVerificationRequest(
    val walletAddress: String,
    val signature: String,
    val message: String
)

data class AuthToken(val token: String)
```

### Example 2: Hybrid Authentication (Web2 + Web3)

```kotlin
@Service
class HybridAuthenticationService(
    private val hybridAuthService: HybridAuthService,
    private val userRepository: UserRepository
) {
    
    /**
     * Authenticate user with either email/password or wallet signature
     */
    fun authenticate(request: AuthRequest): User {
        val authResponse = hybridAuthService.authenticate(request)
        
        // Find or create user
        val user = when (authResponse.authType) {
            AuthType.EMAIL_PASSWORD -> {
                userRepository.findByEmail(authResponse.email!!)
                    ?: createUser(authResponse.email, null)
            }
            AuthType.WALLET_SIGNATURE -> {
                userRepository.findByWalletAddress(authResponse.walletAddress!!)
                    ?: createUser(null, authResponse.walletAddress)
            }
        }
        
        return user
    }
    
    private fun createUser(email: String?, walletAddress: String?): User {
        return User(
            id = UUID.randomUUID(),
            email = email,
            walletAddress = walletAddress,
            createdAt = Instant.now()
        )
    }
}

@Entity
data class User(
    @Id
    val id: UUID,
    val email: String?,
    val walletAddress: String?,
    val createdAt: Instant
)
```

## Wallet Operations

### Example 3: Get Wallet Balance

```kotlin
@Service
class WalletService(private val web3Service: Web3Service) {
    
    /**
     * Get wallet balance in ETH
     */
    fun getWalletBalance(address: String): WalletBalance {
        val balance = web3Service.getWalletBalance(address, BlockchainNetwork.ETHEREUM)
        val nonce = web3Service.getTransactionCount(address, BlockchainNetwork.ETHEREUM)
        
        return WalletBalance(
            address = address,
            balance = balance.toPlainString(),
            nonce = nonce.toLong(),
            network = "Ethereum"
        )
    }
    
    /**
     * Get wallet balance on multiple networks
     */
    fun getMultiChainBalance(address: String): Map<String, WalletBalance> {
        return mapOf(
            "ethereum" to WalletBalance(
                address = address,
                balance = web3Service.getWalletBalance(address, BlockchainNetwork.ETHEREUM).toPlainString(),
                nonce = web3Service.getTransactionCount(address, BlockchainNetwork.ETHEREUM).toLong(),
                network = "Ethereum"
            ),
            "polygon" to WalletBalance(
                address = address,
                balance = web3Service.getWalletBalance(address, BlockchainNetwork.POLYGON).toPlainString(),
                nonce = web3Service.getTransactionCount(address, BlockchainNetwork.POLYGON).toLong(),
                network = "Polygon"
            )
        )
    }
}

data class WalletBalance(
    val address: String,
    val balance: String,
    val nonce: Long,
    val network: String
)
```

### Example 4: Validate and Format Addresses

```kotlin
@Service
class AddressService(private val web3Service: Web3Service) {
    
    /**
     * Validate and normalize address
     */
    fun normalizeAddress(address: String): String? {
        return if (web3Service.isValidAddress(address)) {
            web3Service.toChecksumAddress(address)
        } else {
            null
        }
    }
    
    /**
     * Batch validate addresses
     */
    fun validateAddresses(addresses: List<String>): Map<String, Boolean> {
        return addresses.associateWith { web3Service.isValidAddress(it) }
    }
}
```

## Smart Contract Interaction

### Example 5: ERC-20 Token Operations

```kotlin
@Service
class TokenService(private val smartContractService: SmartContractService) {
    
    /**
     * Get token balance for wallet
     */
    fun getTokenBalance(
        contractAddress: String,
        walletAddress: String
    ): TokenBalance {
        val balance = smartContractService.getERC20Balance(contractAddress, walletAddress)
        val decimals = smartContractService.getERC20Decimals(contractAddress)
        
        // Convert from smallest unit to human-readable format
        val humanReadableBalance = balance.toBigDecimal()
            .divide(BigDecimal.TEN.pow(decimals))
        
        return TokenBalance(
            contractAddress = contractAddress,
            walletAddress = walletAddress,
            balance = humanReadableBalance.toPlainString(),
            decimals = decimals
        )
    }
    
    /**
     * Get token metadata
     */
    fun getTokenMetadata(contractAddress: String): TokenMetadata {
        return TokenMetadata(
            contractAddress = contractAddress,
            name = smartContractService.getERC20Name(contractAddress),
            symbol = smartContractService.getERC20Symbol(contractAddress),
            decimals = smartContractService.getERC20Decimals(contractAddress)
        )
    }
    
    /**
     * Prepare token transfer transaction
     */
    fun prepareTokenTransfer(
        contractAddress: String,
        toAddress: String,
        amount: BigDecimal,
        decimals: Int
    ): TransactionData {
        // Convert human-readable amount to smallest unit
        val amountInSmallestUnit = amount.multiply(BigDecimal.TEN.pow(decimals)).toBigInteger()
        
        val data = smartContractService.prepareERC20Transfer(toAddress, amountInSmallestUnit)
        
        return TransactionData(
            to = contractAddress,
            data = data,
            value = "0"
        )
    }
}

data class TokenBalance(
    val contractAddress: String,
    val walletAddress: String,
    val balance: String,
    val decimals: Int
)

data class TokenMetadata(
    val contractAddress: String,
    val name: String,
    val symbol: String,
    val decimals: Int
)

data class TransactionData(
    val to: String,
    val data: String,
    val value: String
)
```

### Example 6: Multi-Token Portfolio

```kotlin
@Service
class PortfolioService(
    private val smartContractService: SmartContractService,
    private val web3Service: Web3Service
) {
    
    /**
     * Get user's token portfolio
     */
    fun getPortfolio(walletAddress: String, tokenAddresses: List<String>): Portfolio {
        val tokens = tokenAddresses.map { contractAddress ->
            val balance = smartContractService.getERC20Balance(contractAddress, walletAddress)
            val metadata = TokenMetadata(
                contractAddress = contractAddress,
                name = smartContractService.getERC20Name(contractAddress),
                symbol = smartContractService.getERC20Symbol(contractAddress),
                decimals = smartContractService.getERC20Decimals(contractAddress)
            )
            
            PortfolioToken(
                metadata = metadata,
                balance = balance.toString()
            )
        }
        
        val ethBalance = web3Service.getWalletBalance(walletAddress)
        
        return Portfolio(
            walletAddress = walletAddress,
            ethBalance = ethBalance.toPlainString(),
            tokens = tokens
        )
    }
}

data class PortfolioToken(
    val metadata: TokenMetadata,
    val balance: String
)

data class Portfolio(
    val walletAddress: String,
    val ethBalance: String,
    val tokens: List<PortfolioToken>
)
```

## Multi-Chain Support

### Example 7: Cross-Chain Balance Query

```kotlin
@Service
class CrossChainService(private val web3Service: Web3Service) {
    
    /**
     * Get balance on all supported networks
     */
    fun getBalanceAllNetworks(address: String): Map<String, NetworkBalance> {
        return BlockchainNetwork.values().associate { network ->
            network.name to NetworkBalance(
                network = network.name,
                chainId = network.chainId,
                balance = web3Service.getWalletBalance(address, network).toPlainString(),
                gasPrice = web3Service.getGasPrice(network).toString()
            )
        }
    }
    
    /**
     * Find cheapest network for transaction
     */
    fun findCheapestNetwork(address: String): BlockchainNetwork {
        return BlockchainNetwork.values()
            .minByOrNull { web3Service.getGasPrice(it) }
            ?: BlockchainNetwork.ETHEREUM
    }
}

data class NetworkBalance(
    val network: String,
    val chainId: Long,
    val balance: String,
    val gasPrice: String
)
```

## Error Handling

### Example 8: Robust Error Handling

```kotlin
@Service
class RobustWeb3Service(
    private val web3Service: Web3Service,
    private val logger: Logger
) {
    
    /**
     * Get balance with fallback and error handling
     */
    fun getBalanceSafely(address: String): BigDecimal {
        return try {
            if (!web3Service.isValidAddress(address)) {
                logger.warn("Invalid address format: $address")
                return BigDecimal.ZERO
            }
            
            web3Service.getWalletBalance(address)
        } catch (e: Exception) {
            logger.error("Error getting wallet balance for $address", e)
            BigDecimal.ZERO
        }
    }
    
    /**
     * Verify signature with detailed error handling
     */
    fun verifySignatureSafely(
        address: String,
        signature: String,
        message: String
    ): Result<Boolean> {
        return try {
            if (!web3Service.isValidAddress(address)) {
                return Result.failure(IllegalArgumentException("Invalid address format"))
            }
            
            if (!signature.startsWith("0x") || signature.length != 132) {
                return Result.failure(IllegalArgumentException("Invalid signature format"))
            }
            
            val isValid = web3Service.verifyWalletSignature(address, signature, message)
            Result.success(isValid)
        } catch (e: Exception) {
            logger.error("Error verifying signature", e)
            Result.failure(e)
        }
    }
}
```

## Testing

### Example 9: Unit Tests

```kotlin
@SpringBootTest
class Web3ServiceTest {
    @Autowired
    private lateinit var web3Service: Web3Service
    
    @Test
    fun testValidateAddress() {
        val validAddress = "0x1234567890123456789012345678901234567890"
        assertTrue(web3Service.isValidAddress(validAddress))
    }
    
    @Test
    fun testInvalidAddress() {
        val invalidAddress = "0x123"
        assertFalse(web3Service.isValidAddress(invalidAddress))
    }
    
    @Test
    fun testChecksumAddress() {
        val address = "0x1234567890123456789012345678901234567890"
        val checksum = web3Service.toChecksumAddress(address)
        assertTrue(checksum.startsWith("0x"))
        assertEquals(42, checksum.length)
    }
}
```

### Example 10: Integration Tests with Ganache

```kotlin
@SpringBootTest
@Testcontainers
class Web3IntegrationTest {
    companion object {
        @Container
        val ganache = GenericContainer<Nothing>("trufflesuite/ganache:latest")
            .withExposedPorts(8545)
            .withEnv("MNEMONIC", "test test test test test test test test test test test junk")
    }
    
    @Autowired
    private lateinit var web3Service: Web3Service
    
    @Test
    fun testGetWalletBalance() {
        // Ganache default account
        val address = "0x90F8bf6A479f320ead074411a4B0e7944Ea8c9C1"
        val balance = web3Service.getWalletBalance(address)
        assertTrue(balance > BigDecimal.ZERO)
    }
}
```

## References

- [Web3j Documentation](https://docs.web3j.io/)
- [Ethereum JSON-RPC API](https://ethereum.org/en/developers/docs/apis/json-rpc/)
- [ERC-20 Token Standard](https://eips.ethereum.org/EIPS/eip-20)
- [ERC-721 NFT Standard](https://eips.ethereum.org/EIPS/eip-721)
- [SIWE Specification](https://eips.ethereum.org/EIPS/eip-4361)
