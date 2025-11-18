# Web3 Integration Guide

This guide explains how to integrate Web3 capabilities into the Spring Boot enterprise boilerplate.

## Overview

The boilerplate includes a complete Web3 module (`modules/web3/`) that provides:

- **SIWE Authentication**: Sign-In with Ethereum (EIP-4361) for wallet-based authentication
- **Smart Contract Interaction**: ERC-20 and ERC-721 token support
- **Multi-Chain Support**: Ethereum, Polygon, Arbitrum, Base, Optimism
- **Wallet Operations**: Balance queries, transaction counts, gas estimation
- **Mode-Based Configuration**: Web2, Web3, or Hybrid authentication modes

## Quick Start

### 1. Enable Web3

Set environment variable:

```bash
export WEB3_MODE=hybrid  # web2 (default) | web3 | hybrid
export ETHEREUM_RPC_URL=https://eth-mainnet.g.alchemy.com/v2/YOUR_KEY
export POLYGON_RPC_URL=https://polygon-mainnet.g.alchemy.com/v2/YOUR_KEY
```

### 2. Update Configuration

Add to `app/src/main/resources/application.yml`:

```yaml
app:
  web3-mode: ${WEB3_MODE:web2}

web3:
  enabled: ${app.web3-mode != 'web2'}
  networks:
    ethereum:
      rpc-url: ${ETHEREUM_RPC_URL:https://eth-mainnet.g.alchemy.com/v2/demo}
      chain-id: 1
    polygon:
      rpc-url: ${POLYGON_RPC_URL:https://polygon-mainnet.g.alchemy.com/v2/demo}
      chain-id: 137
```

### 3. Start Application

```bash
./gradlew bootRun
```

### 4. Test Web3 Endpoints

```bash
# Get authentication mode
curl http://localhost:8080/api/v1/web3/auth/mode

# Generate nonce for SIWE
curl -X POST http://localhost:8080/api/v1/web3/auth/nonce

# Get wallet balance
curl http://localhost:8080/api/v1/web3/wallet/0x1234.../balance
```

## Architecture

### Module Structure

```
modules/web3/
├── src/main/kotlin/com/example/web3/
│   ├── service/
│   │   ├── Web3Service.kt              # Blockchain interaction
│   │   ├── SmartContractService.kt     # ERC-20/ERC-721 support
│   │   └── HybridAuthService.kt        # Web2/Web3 authentication
│   ├── interfaces/
│   │   └── Web3Controller.kt           # REST API endpoints
│   └── config/
│       └── Web3Configuration.kt        # Spring configuration
└── build.gradle.kts
```

### Key Services

#### Web3Service

Handles blockchain interaction:

- Wallet balance queries
- Transaction count (nonce)
- Gas price estimation
- Address validation
- Network information

#### SmartContractService

Handles smart contract interaction:

- ERC-20 token balance queries
- Token metadata (name, symbol, decimals)
- Transaction preparation (transfer, approve)
- ERC-721 NFT support (extensible)

#### HybridAuthService

Handles authentication:

- SIWE message generation
- Signature verification
- Nonce management
- Mode-based authentication (Web2/Web3/Hybrid)

## Authentication Modes

### Web2 Mode (Default)

```bash
export WEB3_MODE=web2
```

- Traditional email/password authentication
- No blockchain interaction
- Suitable for enterprise applications
- Web3 endpoints disabled

### Web3 Mode

```bash
export WEB3_MODE=web3
```

- Wallet-only authentication
- Users sign messages with their wallet
- No email/password required
- Suitable for crypto-native applications

### Hybrid Mode

```bash
export WEB3_MODE=hybrid
```

- Both email/password and wallet authentication
- Users choose their preferred method
- Gradual migration path from Web2 to Web3
- Suitable for transitioning applications

## Smart Contract Integration

### Deploy Contracts

The boilerplate includes Solidity contract templates:

```
contracts/
├── MyToken.sol      # ERC-20 token template
└── MyNFT.sol        # ERC-721 NFT template
```

#### Compile with Hardhat

```bash
# Install Hardhat
npm install --save-dev hardhat

# Initialize project
npx hardhat

# Compile contracts
npx hardhat compile

# Deploy to testnet
npx hardhat run scripts/deploy.js --network sepolia
```

#### Generate Kotlin Wrappers

```bash
# Install Web3j CLI
npm install -g web3j

# Generate wrapper from ABI
web3j generate solidity -a MyToken.json -o src/main/kotlin -p com.example.web3.contracts
```

### Use Contracts in Kotlin

```kotlin
@Service
class TokenService(private val smartContractService: SmartContractService) {
    
    fun getTokenBalance(contractAddress: String, walletAddress: String): BigInteger {
        return smartContractService.getERC20Balance(contractAddress, walletAddress)
    }
    
    fun getTokenInfo(contractAddress: String): TokenInfo {
        return TokenInfo(
            name = smartContractService.getERC20Name(contractAddress),
            symbol = smartContractService.getERC20Symbol(contractAddress),
            decimals = smartContractService.getERC20Decimals(contractAddress)
        )
    }
    
    fun prepareTransfer(contractAddress: String, toAddress: String, amount: BigInteger): String {
        return smartContractService.prepareERC20Transfer(toAddress, amount)
    }
}
```

## Multi-Chain Support

The boilerplate supports multiple blockchain networks:

| Network | Chain ID | RPC Provider |
|---------|----------|--------------|
| Ethereum | 1 | Alchemy, Infura, QuickNode |
| Polygon | 137 | Alchemy, Infura, QuickNode |
| Arbitrum | 42161 | Alchemy, Infura, QuickNode |
| Base | 8453 | Alchemy, Infura, QuickNode |
| Optimism | 10 | Alchemy, Infura, QuickNode |

### Query Different Networks

```kotlin
// Ethereum
val ethBalance = web3Service.getWalletBalance(address, BlockchainNetwork.ETHEREUM)

// Polygon
val polyBalance = web3Service.getWalletBalance(address, BlockchainNetwork.POLYGON)

// Arbitrum
val arbBalance = web3Service.getWalletBalance(address, BlockchainNetwork.ARBITRUM)
```

## REST API Reference

### Authentication Endpoints

#### Generate Nonce

```
POST /api/v1/web3/auth/nonce
```

#### Create SIWE Message

```
POST /api/v1/web3/auth/siwe-message
?walletAddress=0x...&nonce=...&domain=example.com&chainId=1
```

#### Verify Signature

```
POST /api/v1/web3/auth/verify-signature
Content-Type: application/json

{
  "type": "WALLET_SIGNATURE",
  "walletAddress": "0x...",
  "signature": "0x...",
  "message": "..."
}
```

#### Get Auth Mode

```
GET /api/v1/web3/auth/mode
```

### Wallet Endpoints

#### Get Balance

```
GET /api/v1/web3/wallet/{address}/balance?network=ETHEREUM
```

#### Get Nonce

```
GET /api/v1/web3/wallet/{address}/nonce?network=ETHEREUM
```

#### Validate Address

```
GET /api/v1/web3/wallet/validate/{address}
```

### Network Endpoints

#### Get Network Info

```
GET /api/v1/web3/network/{network}/info
```

#### Get Gas Price

```
GET /api/v1/web3/network/{network}/gas-price
```

### Smart Contract Endpoints

#### Get ERC-20 Balance

```
GET /api/v1/web3/contract/erc20/{contractAddress}/balance/{walletAddress}?network=ETHEREUM
```

#### Get ERC-20 Info

```
GET /api/v1/web3/contract/erc20/{contractAddress}/info?network=ETHEREUM
```

#### Prepare Transfer

```
POST /api/v1/web3/contract/erc20/transfer/prepare
Content-Type: application/json

{
  "contractAddress": "0x...",
  "toAddress": "0x...",
  "amount": "1000000000000000000"
}
```

## Testing

### Unit Tests

```kotlin
@SpringBootTest
class Web3ServiceTest {
    @Autowired
    private lateinit var web3Service: Web3Service
    
    @Test
    fun testValidateAddress() {
        val address = "0x1234567890123456789012345678901234567890"
        assertTrue(web3Service.isValidAddress(address))
    }
}
```

### Integration Tests with Ganache

```kotlin
@SpringBootTest
@Testcontainers
class Web3IntegrationTest {
    companion object {
        @Container
        val ganache = GenericContainer<Nothing>("trufflesuite/ganache:latest")
            .withExposedPorts(8545)
    }
    
    @Test
    fun testWalletBalance() {
        val balance = web3Service.getWalletBalance("0x...")
        assertNotNull(balance)
    }
}
```

## Security Considerations

### 1. Private Key Management

- Never store private keys in code
- Use environment variables or secret managers
- Use hardware wallets for production

### 2. Signature Verification

- Always verify signatures on backend
- Never trust frontend verification
- Use cryptographically secure libraries

### 3. Rate Limiting

- Implement rate limiting on authentication endpoints
- Prevent brute force attacks
- Log suspicious activity

### 4. Address Validation

- Validate address format before processing
- Use checksum addresses for consistency
- Prevent address spoofing

### 5. RPC Security

- Use HTTPS for RPC endpoints
- Implement API key rotation
- Monitor RPC usage for anomalies

## Deployment

### Docker

```dockerfile
FROM openjdk:21-slim

ENV WEB3_MODE=hybrid
ENV ETHEREUM_RPC_URL=https://eth-mainnet.g.alchemy.com/v2/YOUR_KEY

COPY build/libs/app-0.0.1-SNAPSHOT.jar app.jar
ENTRYPOINT ["java", "-jar", "app.jar"]
```

### Kubernetes

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: enterprise-app
spec:
  template:
    spec:
      containers:
      - name: app
        image: enterprise-app:latest
        env:
        - name: WEB3_MODE
          value: "hybrid"
        - name: ETHEREUM_RPC_URL
          valueFrom:
            secretKeyRef:
              name: web3-secrets
              key: ethereum-rpc-url
```

## Troubleshooting

### Web3 Endpoints Return 404

1. Check `web3.enabled` is true in configuration
2. Verify `WEB3_MODE` is not "web2"
3. Check web3 module is included in app dependencies

### Signature Verification Fails

1. Verify message format matches exactly
2. Check address is in correct format (0x...)
3. Ensure signature is valid hex string
4. Check nonce hasn't expired

### RPC Connection Issues

1. Verify RPC URL is correct
2. Check API key is valid
3. Ensure network is supported
4. Check rate limits on RPC provider

## References

- [Web3j Documentation](https://docs.web3j.io/)
- [SIWE Specification (EIP-4361)](https://eips.ethereum.org/EIPS/eip-4361)
- [Ethereum JSON-RPC API](https://ethereum.org/en/developers/docs/apis/json-rpc/)
- [OpenZeppelin Contracts](https://docs.openzeppelin.com/contracts/)
- [Hardhat Documentation](https://hardhat.org/docs)
- [MetaMask Documentation](https://docs.metamask.io/)
- [WalletConnect Documentation](https://docs.walletconnect.com/)
