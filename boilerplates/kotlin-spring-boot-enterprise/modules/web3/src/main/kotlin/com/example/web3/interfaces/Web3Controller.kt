package com.example.web3.interfaces

import com.example.web3.service.*
import org.springframework.boot.autoconfigure.condition.ConditionalOnProperty
import org.springframework.http.ResponseEntity
import org.springframework.web.bind.annotation.*
import java.math.BigDecimal
import java.math.BigInteger

/**
 * REST API for Web3 operations
 * Only available when web3.enabled=true
 */
@RestController
@RequestMapping("/api/v1/web3")
@ConditionalOnProperty(name = "web3.enabled", havingValue = "true")
class Web3Controller(
    private val web3Service: Web3Service,
    private val smartContractService: SmartContractService,
    private val hybridAuthService: HybridAuthService
) {
    
    // ==================== Authentication Endpoints ====================
    
    /**
     * Generate nonce for SIWE authentication
     */
    @PostMapping("/auth/nonce")
    fun generateNonce(): ResponseEntity<Map<String, String>> {
        val nonce = hybridAuthService.generateNonce()
        return ResponseEntity.ok(mapOf("nonce" to nonce))
    }
    
    /**
     * Create SIWE message for user to sign
     */
    @PostMapping("/auth/siwe-message")
    fun createSIWEMessage(
        @RequestParam walletAddress: String,
        @RequestParam nonce: String,
        @RequestParam(defaultValue = "example.com") domain: String,
        @RequestParam(defaultValue = "1") chainId: Long
    ): ResponseEntity<Map<String, String>> {
        val message = hybridAuthService.createSIWEMessage(walletAddress, nonce, domain, chainId)
        return ResponseEntity.ok(mapOf("message" to message))
    }
    
    /**
     * Authenticate with wallet signature (SIWE)
     */
    @PostMapping("/auth/verify-signature")
    fun verifySignature(@RequestBody request: AuthRequest): ResponseEntity<AuthResponse> {
        val response = hybridAuthService.authenticate(request)
        return ResponseEntity.ok(response)
    }
    
    /**
     * Get current authentication mode
     */
    @GetMapping("/auth/mode")
    fun getAuthMode(): ResponseEntity<Map<String, Any>> {
        return ResponseEntity.ok(mapOf(
            "mode" to hybridAuthService.getAuthMode(),
            "web2Enabled" to hybridAuthService.isWeb2Enabled(),
            "web3Enabled" to hybridAuthService.isWeb3Enabled()
        ))
    }
    
    // ==================== Wallet Endpoints ====================
    
    /**
     * Get wallet balance
     */
    @GetMapping("/wallet/{address}/balance")
    fun getWalletBalance(
        @PathVariable address: String,
        @RequestParam(defaultValue = "ETHEREUM") network: String
    ): ResponseEntity<Map<String, Any>> {
        val blockchainNetwork = BlockchainNetwork.valueOf(network.uppercase())
        val balance = web3Service.getWalletBalance(address, blockchainNetwork)
        
        return ResponseEntity.ok(mapOf(
            "address" to address,
            "balance" to balance.toPlainString(),
            "network" to network,
            "unit" to "ETH"
        ))
    }
    
    /**
     * Get transaction count (nonce) for address
     */
    @GetMapping("/wallet/{address}/nonce")
    fun getTransactionCount(
        @PathVariable address: String,
        @RequestParam(defaultValue = "ETHEREUM") network: String
    ): ResponseEntity<Map<String, Any>> {
        val blockchainNetwork = BlockchainNetwork.valueOf(network.uppercase())
        val nonce = web3Service.getTransactionCount(address, blockchainNetwork)
        
        return ResponseEntity.ok(mapOf(
            "address" to address,
            "nonce" to nonce.toString(),
            "network" to network
        ))
    }
    
    /**
     * Validate Ethereum address
     */
    @GetMapping("/wallet/validate/{address}")
    fun validateAddress(@PathVariable address: String): ResponseEntity<Map<String, Any>> {
        val isValid = web3Service.isValidAddress(address)
        val checksumAddress = if (isValid) web3Service.toChecksumAddress(address) else null
        
        return ResponseEntity.ok(mapOf(
            "address" to address,
            "isValid" to isValid,
            "checksumAddress" to checksumAddress
        ))
    }
    
    // ==================== Network Endpoints ====================
    
    /**
     * Get network information
     */
    @GetMapping("/network/{network}/info")
    fun getNetworkInfo(@PathVariable network: String): ResponseEntity<Map<String, Any>> {
        val blockchainNetwork = BlockchainNetwork.valueOf(network.uppercase())
        val info = web3Service.getNetworkInfo(blockchainNetwork)
        
        return ResponseEntity.ok(mapOf(
            "network" to info.network.name,
            "chainId" to info.network.chainId,
            "blockNumber" to info.blockNumber,
            "gasPrice" to info.gasPrice,
            "isConnected" to info.isConnected
        ))
    }
    
    /**
     * Get gas price
     */
    @GetMapping("/network/{network}/gas-price")
    fun getGasPrice(@PathVariable network: String): ResponseEntity<Map<String, Any>> {
        val blockchainNetwork = BlockchainNetwork.valueOf(network.uppercase())
        val gasPrice = web3Service.getGasPrice(blockchainNetwork)
        
        return ResponseEntity.ok(mapOf(
            "network" to network,
            "gasPrice" to gasPrice.toString(),
            "unit" to "wei"
        ))
    }
    
    // ==================== Smart Contract Endpoints ====================
    
    /**
     * Get ERC-20 token balance
     */
    @GetMapping("/contract/erc20/{contractAddress}/balance/{walletAddress}")
    fun getERC20Balance(
        @PathVariable contractAddress: String,
        @PathVariable walletAddress: String,
        @RequestParam(defaultValue = "ETHEREUM") network: String
    ): ResponseEntity<Map<String, Any>> {
        val blockchainNetwork = BlockchainNetwork.valueOf(network.uppercase())
        val balance = smartContractService.getERC20Balance(contractAddress, walletAddress, blockchainNetwork)
        val decimals = smartContractService.getERC20Decimals(contractAddress, blockchainNetwork)
        val name = smartContractService.getERC20Name(contractAddress, blockchainNetwork)
        val symbol = smartContractService.getERC20Symbol(contractAddress, blockchainNetwork)
        
        return ResponseEntity.ok(mapOf(
            "contractAddress" to contractAddress,
            "walletAddress" to walletAddress,
            "balance" to balance.toString(),
            "decimals" to decimals,
            "name" to name,
            "symbol" to symbol,
            "network" to network
        ))
    }
    
    /**
     * Get ERC-20 token info
     */
    @GetMapping("/contract/erc20/{contractAddress}/info")
    fun getERC20Info(
        @PathVariable contractAddress: String,
        @RequestParam(defaultValue = "ETHEREUM") network: String
    ): ResponseEntity<Map<String, Any>> {
        val blockchainNetwork = BlockchainNetwork.valueOf(network.uppercase())
        val name = smartContractService.getERC20Name(contractAddress, blockchainNetwork)
        val symbol = smartContractService.getERC20Symbol(contractAddress, blockchainNetwork)
        val decimals = smartContractService.getERC20Decimals(contractAddress, blockchainNetwork)
        
        return ResponseEntity.ok(mapOf(
            "contractAddress" to contractAddress,
            "name" to name,
            "symbol" to symbol,
            "decimals" to decimals,
            "network" to network
        ))
    }
    
    /**
     * Prepare ERC-20 transfer transaction
     */
    @PostMapping("/contract/erc20/transfer/prepare")
    fun prepareERC20Transfer(
        @RequestBody request: ERC20TransferRequest
    ): ResponseEntity<Map<String, Any>> {
        val data = smartContractService.prepareERC20Transfer(request.toAddress, request.amount)
        
        return ResponseEntity.ok(mapOf(
            "contractAddress" to request.contractAddress,
            "toAddress" to request.toAddress,
            "amount" to request.amount.toString(),
            "data" to data
        ))
    }
}

data class ERC20TransferRequest(
    val contractAddress: String,
    val toAddress: String,
    val amount: BigInteger
)
