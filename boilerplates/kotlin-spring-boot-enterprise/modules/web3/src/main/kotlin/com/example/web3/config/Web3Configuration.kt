package com.example.web3.config

import org.springframework.boot.autoconfigure.condition.ConditionalOnProperty
import org.springframework.context.annotation.Configuration
import org.springframework.context.annotation.Bean
import org.springframework.beans.factory.annotation.Value
import org.slf4j.LoggerFactory

/**
 * Web3 Configuration
 * Enables Web3 features when web3.enabled=true
 */
@Configuration
@ConditionalOnProperty(name = "web3.enabled", havingValue = "true")
class Web3Configuration {
    private val logger = LoggerFactory.getLogger(javaClass)
    
    @Value("\${app.web3-mode:web2}")
    private lateinit var web3Mode: String
    
    @Value("\${web3.networks.ethereum.rpc-url:https://eth-mainnet.g.alchemy.com/v2/demo}")
    private lateinit var ethereumRpcUrl: String
    
    @Value("\${web3.networks.polygon.rpc-url:https://polygon-mainnet.g.alchemy.com/v2/demo}")
    private lateinit var polygonRpcUrl: String
    
    init {
        logger.info("Initializing Web3 Configuration")
    }
    
    @Bean
    fun web3ConfigurationInfo(): Web3ConfigInfo {
        logger.info("Web3 Mode: $web3Mode")
        logger.info("Ethereum RPC: $ethereumRpcUrl")
        logger.info("Polygon RPC: $polygonRpcUrl")
        
        return Web3ConfigInfo(
            mode = web3Mode,
            ethereumRpcUrl = ethereumRpcUrl,
            polygonRpcUrl = polygonRpcUrl
        )
    }
}

data class Web3ConfigInfo(
    val mode: String,
    val ethereumRpcUrl: String,
    val polygonRpcUrl: String
)
