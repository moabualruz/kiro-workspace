package com.example.web3.service

import org.slf4j.LoggerFactory
import org.springframework.beans.factory.annotation.Value
import org.springframework.stereotype.Service
import org.web3j.abi.FunctionEncoder
import org.web3j.abi.FunctionReturnDecoder
import org.web3j.abi.TypeReference
import org.web3j.abi.datatypes.Address
import org.web3j.abi.datatypes.Function
import org.web3j.abi.datatypes.Uint
import org.web3j.abi.datatypes.Utf8String
import org.web3j.protocol.core.DefaultBlockParameterName
import org.web3j.protocol.core.methods.request.Transaction
import org.web3j.utils.Numeric
import java.math.BigInteger

/**
 * Smart Contract Service for ERC-20 and ERC-721 token interaction
 * Provides utilities for reading contract state and preparing transactions
 */
@Service
class SmartContractService(
    private val web3Service: Web3Service,
    
    @Value("\${web3.enabled:false}")
    private val web3Enabled: Boolean
) {
    private val logger = LoggerFactory.getLogger(javaClass)
    
    /**
     * Call a read-only contract function (no state change)
     * 
     * @param contractAddress Contract address (0x...)
     * @param function Function to call
     * @param network Blockchain network
     * @return Function result
     */
    fun callFunction(
        contractAddress: String,
        function: Function,
        network: BlockchainNetwork = BlockchainNetwork.ETHEREUM
    ): List<Any> {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot call function")
                return emptyList()
            }
            
            val web3j = web3Service.getWeb3j(network)
            val encodedFunction = FunctionEncoder.encode(function)
            
            val response = web3j.ethCall(
                Transaction.createEthCallTransaction(null, contractAddress, encodedFunction),
                DefaultBlockParameterName.LATEST
            ).send()
            
            if (response.hasError()) {
                logger.error("Contract call error: ${response.error.message}")
                return emptyList()
            }
            
            FunctionReturnDecoder.decode(response.value, function.outputParameters)
        } catch (e: Exception) {
            logger.error("Error calling contract function", e)
            emptyList()
        }
    }
    
    /**
     * Get ERC-20 token balance
     * 
     * @param contractAddress ERC-20 contract address
     * @param walletAddress Wallet address to check balance
     * @param network Blockchain network
     * @return Token balance (in smallest unit, e.g., wei for ETH)
     */
    fun getERC20Balance(
        contractAddress: String,
        walletAddress: String,
        network: BlockchainNetwork = BlockchainNetwork.ETHEREUM
    ): BigInteger {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot get ERC-20 balance")
                return BigInteger.ZERO
            }
            
            // balanceOf(address) function
            val function = Function(
                "balanceOf",
                listOf(Address(walletAddress)),
                listOf(TypeReference.create(Uint::class.java))
            )
            
            val result = callFunction(contractAddress, function, network)
            if (result.isNotEmpty() && result[0] is Uint) {
                (result[0] as Uint).value
            } else {
                BigInteger.ZERO
            }
        } catch (e: Exception) {
            logger.error("Error getting ERC-20 balance", e)
            BigInteger.ZERO
        }
    }
    
    /**
     * Get ERC-20 token decimals
     * 
     * @param contractAddress ERC-20 contract address
     * @param network Blockchain network
     * @return Token decimals (typically 18)
     */
    fun getERC20Decimals(
        contractAddress: String,
        network: BlockchainNetwork = BlockchainNetwork.ETHEREUM
    ): Int {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot get ERC-20 decimals")
                return 18
            }
            
            // decimals() function
            val function = Function(
                "decimals",
                emptyList(),
                listOf(TypeReference.create(Uint::class.java))
            )
            
            val result = callFunction(contractAddress, function, network)
            if (result.isNotEmpty() && result[0] is Uint) {
                (result[0] as Uint).value.toInt()
            } else {
                18
            }
        } catch (e: Exception) {
            logger.error("Error getting ERC-20 decimals", e)
            18
        }
    }
    
    /**
     * Get ERC-20 token name
     * 
     * @param contractAddress ERC-20 contract address
     * @param network Blockchain network
     * @return Token name
     */
    fun getERC20Name(
        contractAddress: String,
        network: BlockchainNetwork = BlockchainNetwork.ETHEREUM
    ): String {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot get ERC-20 name")
                return ""
            }
            
            // name() function
            val function = Function(
                "name",
                emptyList(),
                listOf(TypeReference.create(Utf8String::class.java))
            )
            
            val result = callFunction(contractAddress, function, network)
            if (result.isNotEmpty() && result[0] is Utf8String) {
                (result[0] as Utf8String).value
            } else {
                ""
            }
        } catch (e: Exception) {
            logger.error("Error getting ERC-20 name", e)
            ""
        }
    }
    
    /**
     * Get ERC-20 token symbol
     * 
     * @param contractAddress ERC-20 contract address
     * @param network Blockchain network
     * @return Token symbol
     */
    fun getERC20Symbol(
        contractAddress: String,
        network: BlockchainNetwork = BlockchainNetwork.ETHEREUM
    ): String {
        return try {
            if (!web3Enabled) {
                logger.warn("Web3 is disabled, cannot get ERC-20 symbol")
                return ""
            }
            
            // symbol() function
            val function = Function(
                "symbol",
                emptyList(),
                listOf(TypeReference.create(Utf8String::class.java))
            )
            
            val result = callFunction(contractAddress, function, network)
            if (result.isNotEmpty() && result[0] is Utf8String) {
                (result[0] as Utf8String).value
            } else {
                ""
            }
        } catch (e: Exception) {
            logger.error("Error getting ERC-20 symbol", e)
            ""
        }
    }
    
    /**
     * Prepare ERC-20 transfer transaction data
     * 
     * @param toAddress Recipient address
     * @param amount Amount to transfer (in smallest unit)
     * @return Encoded transaction data (0x...)
     */
    fun prepareERC20Transfer(toAddress: String, amount: BigInteger): String {
        return try {
            // transfer(address,uint256) function
            val function = Function(
                "transfer",
                listOf(Address(toAddress), Uint(amount)),
                emptyList()
            )
            
            FunctionEncoder.encode(function)
        } catch (e: Exception) {
            logger.error("Error preparing ERC-20 transfer", e)
            "0x"
        }
    }
    
    /**
     * Prepare ERC-20 approve transaction data (for spending allowance)
     * 
     * @param spenderAddress Address allowed to spend tokens
     * @param amount Amount allowed to spend
     * @return Encoded transaction data (0x...)
     */
    fun prepareERC20Approve(spenderAddress: String, amount: BigInteger): String {
        return try {
            // approve(address,uint256) function
            val function = Function(
                "approve",
                listOf(Address(spenderAddress), Uint(amount)),
                emptyList()
            )
            
            FunctionEncoder.encode(function)
        } catch (e: Exception) {
            logger.error("Error preparing ERC-20 approve", e)
            "0x"
        }
    }
}
