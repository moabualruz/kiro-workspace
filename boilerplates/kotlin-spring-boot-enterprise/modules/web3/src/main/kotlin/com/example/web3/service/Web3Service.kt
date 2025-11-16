package com.example.web3.service

import org.slf4j.LoggerFactory
import org.springframework.beans.factory.annotation.Value
import org.springframework.stereotype.Service
import org.web3j.crypto.Credentials
import org.web3j.crypto.Hash
import org.web3j.crypto.Keys
import org.web3j.crypto.Sign
import org.web3j.protocol.Web3j
import org.web3j.protocol.core.DefaultBlockParameterName
import org.web3j.protocol.core.methods.response.EthGetBalance
import org.web3j.protocol.http.HttpService
import org.web3j.tx.gas.DefaultGasProvider
import org.web3j.utils.Convert
import org.web3j.utils.Numeric
import java.math.BigDecimal
import java.math.BigInteger
import java.util.*

/**
 * Web3 Service for blockchain interaction
 * Handles wallet operations, signature verification, and smart contract interaction
 */
@Service
class Web3Service(
    @Value("\${web3.enabled:false}")
    private val web3Enabled: Boolean,
    
    @Value("\${web3.networks.ethereum.rpc-url:https://eth-mainnet.g.alchemy.com/v2/demo}")
    private val ethereumRpcUrl: String,
    
    @Value("\${web3.networks.polygon.rpc-url:https://polygon-mainnet.g.alchemy.com/v2/demo}")
    private val polygonRpcUrl: String
) {
    private val logger = LoggerFactory.getLogger(javaClass)
    
    private val ethereumWeb3j: Web3j by lazy { Web3j.build(HttpService(ethereumRpcUrl)) }
    private val polygonWeb3j: Web3j by lazy { Web3j.build(HttpService(polygonRpcUrl)) }
    
    /**
     * Get Web3j instance for specified network
     */
    fun getWeb3j(network: BlockchainNetwork = BlockchainNetwork.ETHEREUM): Web3j {
        return when (network) {
            BlockchainNetwork.ETHEREUM -> ethereumWeb3j
            BlockchainNetwork.POLYGON -> polygonWeb3j
        }
    }
    
    /**
     * Verify wallet signature for authentication (SIWE - Sign-In with Ethereum)
     * 
     * @param address Wallet address (0x...)
     * @param signature Signed message (0x...)
     * @param message Original message that was signed
     * @return true if signature is valid and matches the address
     */
    fun verifyWalletSignature(address: String, signature: String, message: String): Boolean {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot verify signature")
                return false
            }
            
            // Normalize address (remove 0x prefix if present)
            val normalizedAddress = address.removePrefix("0x").lowercase()
            
            // Hash the message using Ethereum's message prefix
            val messageHash = Hash.sha3(("\\u0019Ethereum Signed Message:\n" + message.length + message).toByteArray())
            
            // Recover public key from signature
            val signatureData = Sign.SignatureData(
                signature.substring(2, 4).toByte(16),
                Numeric.hexStringToByteArray(signature.substring(4, 66)),
                Numeric.hexStringToByteArray(signature.substring(66, 130))
            )
            
            val recoveredAddress = Sign.signedMessageHashToKey(messageHash, signatureData)
                .let { Keys.getAddress(it) }
                .removePrefix("0x")
                .lowercase()
            
            // Verify recovered address matches provided address
            val isValid = recoveredAddress == normalizedAddress
            
            if (isValid) {
                logger.info("Signature verified for address: $normalizedAddress")
            } else {
                logger.warn("Signature verification failed for address: $normalizedAddress")
            }
            
            isValid
        } catch (e: Exception) {
            logger.error("Error verifying signature", e)
            false
        }
    }
    
    /**
     * Get wallet balance in ETH
     */
    fun getWalletBalance(address: String, network: BlockchainNetwork = BlockchainNetwork.ETHEREUM): BigDecimal {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot get balance")
                return BigDecimal.ZERO
            }
            
            val web3j = getWeb3j(network)
            val balance = web3j.ethGetBalance(address, DefaultBlockParameterName.LATEST).send().balance
            Convert.fromWei(balance.toBigDecimal(), Convert.Unit.ETHER)
        } catch (e: Exception) {
            logger.error("Error getting wallet balance for $address", e)
            BigDecimal.ZERO
        }
    }
    
    /**
     * Get transaction count (nonce) for address
     */
    fun getTransactionCount(address: String, network: BlockchainNetwork = BlockchainNetwork.ETHEREUM): BigInteger {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot get transaction count")
                return BigInteger.ZERO
            }
            
            val web3j = getWeb3j(network)
            web3j.ethGetTransactionCount(address, DefaultBlockParameterName.LATEST).send().transactionCount
        } catch (e: Exception) {
            logger.error("Error getting transaction count for $address", e)
            BigInteger.ZERO
        }
    }
    
    /**
     * Estimate gas for a transaction
     */
    fun estimateGas(
        from: String,
        to: String,
        value: BigInteger = BigInteger.ZERO,
        data: String = "0x",
        network: BlockchainNetwork = BlockchainNetwork.ETHEREUM
    ): BigInteger {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot estimate gas")
                return DefaultGasProvider.GAS_LIMIT
            }
            
            val web3j = getWeb3j(network)
            val transaction = org.web3j.protocol.core.methods.request.Transaction.createFunctionCallTransaction(
                from, null, null, null, to, value, data
            )
            web3j.ethEstimateGas(transaction).send().amountUsed
        } catch (e: Exception) {
            logger.error("Error estimating gas", e)
            DefaultGasProvider.GAS_LIMIT
        }
    }
    
    /**
     * Get current gas price
     */
    fun getGasPrice(network: BlockchainNetwork = BlockchainNetwork.ETHEREUM): BigInteger {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot get gas price")
                return BigInteger.ZERO
            }
            
            val web3j = getWeb3j(network)
            web3j.ethGasPrice().send().gasPrice
        } catch (e: Exception) {
            logger.error("Error getting gas price", e)
            BigInteger.ZERO
        }
    }
    
    /**
     * Validate Ethereum address format
     */
    fun isValidAddress(address: String): Boolean {
        return try {
            Keys.toChecksumAddress(address)
            true
        } catch (e: Exception) {
            false
        }
    }
    
    /**
     * Convert address to checksum format
     */
    fun toChecksumAddress(address: String): String {
        return try {
            Keys.toChecksumAddress(address)
        } catch (e: Exception) {
            logger.error("Error converting address to checksum format", e)
            address
        }
    }
    
    /**
     * Get network information
     */
    fun getNetworkInfo(network: BlockchainNetwork = BlockchainNetwork.ETHEREUM): NetworkInfo {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot get network info")
                return NetworkInfo(network, "0", "0", false)
            }
            
            val web3j = getWeb3j(network)
            val blockNumber = web3j.ethBlockNumber().send().blockNumber.toString()
            val gasPrice = web3j.ethGasPrice().send().gasPrice.toString()
            val isConnected = web3j.web3ClientVersion().send().web3ClientVersion != null
            
            NetworkInfo(network, blockNumber, gasPrice, isConnected)
        } catch (e: Exception) {
            logger.error("Error getting network info", e)
            NetworkInfo(network, "0", "0", false)
        }
    }
}

enum class BlockchainNetwork(val chainId: Long) {
    ETHEREUM(1L),
    POLYGON(137L),
    ARBITRUM(42161L),
    BASE(8453L),
    OPTIMISM(10L)
}

data class NetworkInfo(
    val network: BlockchainNetwork,
    val blockNumber: String,
    val gasPrice: String,
    val isConnected: Boolean
)
