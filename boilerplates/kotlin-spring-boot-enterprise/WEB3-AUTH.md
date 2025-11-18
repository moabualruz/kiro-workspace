# Web3 Authentication Guide

This guide explains how to implement Web3 authentication (Sign-In with Ethereum - SIWE) in the Spring Boot enterprise boilerplate.

## Overview

The boilerplate supports three authentication modes:

### 1. Web2 Mode (Default)

- Traditional email/password authentication
- No blockchain interaction
- Suitable for traditional enterprise applications
- Set `WEB3_MODE=web2` or omit the variable

### 2. Web3 Mode

- Wallet-only authentication using SIWE (Sign-In with Ethereum)
- Users authenticate by signing a message with their wallet
- No email/password required
- Set `WEB3_MODE=web3`

### 3. Hybrid Mode

- Both email/password and wallet authentication
- Users can choose their preferred method
- Allows gradual migration from Web2 to Web3
- Set `WEB3_MODE=hybrid`

## Configuration

### Enable Web3

Add to `application.yml`:

```yaml
app:
  web3-mode: ${WEB3_MODE:web2}  # web2 (default) | web3 | hybrid

web3:
  enabled: ${app.web3-mode != 'web2'}  # Auto-enable for web3/hybrid modes
  networks:
    ethereum:
      rpc-url: ${ETHEREUM_RPC_URL:https://eth-mainnet.g.alchemy.com/v2/YOUR_KEY}
      chain-id: 1
    polygon:
      rpc-url: ${POLYGON_RPC_URL:https://polygon-mainnet.g.alchemy.com/v2/YOUR_KEY}
      chain-id: 137
```

### Environment Variables

```bash
# Set authentication mode
export WEB3_MODE=hybrid

# Set RPC endpoints (get free keys from Alchemy, Infura, or QuickNode)
export ETHEREUM_RPC_URL=https://eth-mainnet.g.alchemy.com/v2/YOUR_KEY
export POLYGON_RPC_URL=https://polygon-mainnet.g.alchemy.com/v2/YOUR_KEY
```

## SIWE Authentication Flow

### Step 1: Generate Nonce

```bash
curl -X POST http://localhost:8080/api/v1/web3/auth/nonce
```

Response:

```json
{
  "nonce": "550e8400-e29b-41d4-a716-446655440000"
}
```

### Step 2: Create SIWE Message

```bash
curl -X POST "http://localhost:8080/api/v1/web3/auth/siwe-message?walletAddress=0x1234...&nonce=550e8400-e29b-41d4-a716-446655440000"
```

Response:

```json
{
  "message": "example.com wants you to sign in with your Ethereum account:\n0x1234...\n\nSign in with Ethereum to the app.\n\nURI: https://example.com\nVersion: 1\nChain ID: 1\nNonce: 550e8400-e29b-41d4-a716-446655440000\nIssued At: 2024-11-16T10:30:00Z\nExpiration Time: 2024-11-16T10:40:00Z"
}
```

### Step 3: User Signs Message

User signs the message with their wallet (MetaMask, WalletConnect, etc.):

```javascript
// Frontend example (using ethers.js)
const signer = provider.getSigner();
const signature = await signer.signMessage(message);
```

### Step 4: Verify Signature

```bash
curl -X POST http://localhost:8080/api/v1/web3/auth/verify-signature \
  -H "Content-Type: application/json" \
  -d '{
    "type": "WALLET_SIGNATURE",
    "walletAddress": "0x1234...",
    "signature": "0xabcd...",
    "message": "example.com wants you to sign in..."
  }'
```

Response:

```json
{
  "userId": "0x1234...",
  "email": null,
  "walletAddress": "0x1234...",
  "authType": "WALLET_SIGNATURE",
  "issuedAt": "2024-11-16T10:30:00Z",
  "expiresAt": "2024-11-16T10:30:00Z"
}
```

## API Endpoints

### Authentication

- `POST /api/v1/web3/auth/nonce` - Generate nonce for SIWE
- `POST /api/v1/web3/auth/siwe-message` - Create SIWE message
- `POST /api/v1/web3/auth/verify-signature` - Verify wallet signature
- `GET /api/v1/web3/auth/mode` - Get current authentication mode

### Wallet Operations

- `GET /api/v1/web3/wallet/{address}/balance` - Get wallet balance
- `GET /api/v1/web3/wallet/{address}/nonce` - Get transaction count
- `GET /api/v1/web3/wallet/validate/{address}` - Validate address format

### Network Information

- `GET /api/v1/web3/network/{network}/info` - Get network info
- `GET /api/v1/web3/network/{network}/gas-price` - Get current gas price

### Smart Contracts (ERC-20)

- `GET /api/v1/web3/contract/erc20/{contractAddress}/balance/{walletAddress}` - Get token balance
- `GET /api/v1/web3/contract/erc20/{contractAddress}/info` - Get token info
- `POST /api/v1/web3/contract/erc20/transfer/prepare` - Prepare transfer transaction

## Kotlin Code Examples

### Verify Wallet Signature

```kotlin
@Service
class AuthService(private val web3Service: Web3Service) {
    fun authenticateWithWallet(address: String, signature: String, message: String): Boolean {
        return web3Service.verifyWalletSignature(address, signature, message)
    }
}
```

### Get Wallet Balance

```kotlin
@Service
class WalletService(private val web3Service: Web3Service) {
    fun getBalance(address: String): BigDecimal {
        return web3Service.getWalletBalance(address, BlockchainNetwork.ETHEREUM)
    }
}
```

### Interact with ERC-20 Token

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
}

data class TokenInfo(val name: String, val symbol: String, val decimals: Int)
```

## Security Best Practices

### 1. Nonce Management

- Generate unique nonce for each authentication attempt
- Store nonce temporarily (e.g., in Redis) with expiration
- Verify nonce matches during signature verification
- Prevents replay attacks

### 2. Message Validation

- Include domain, chain ID, and expiration time in message
- Verify message format matches expected structure
- Check expiration time hasn't passed
- Prevents cross-domain attacks

### 3. Signature Verification

- Always verify signature on backend
- Never trust frontend signature verification
- Use cryptographically secure libraries (Web3j)
- Log failed verification attempts

### 4. Address Validation

- Validate address format before processing
- Convert to checksum address for consistency
- Store addresses in lowercase for database queries
- Prevent address spoofing

### 5. Rate Limiting

- Implement rate limiting on authentication endpoints
- Limit nonce generation per IP/wallet
- Prevent brute force attacks
- Log suspicious activity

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
    
    @Test
    fun testChecksumAddress() {
        val address = "0x1234567890123456789012345678901234567890"
        val checksum = web3Service.toChecksumAddress(address)
        assertTrue(checksum.startsWith("0x"))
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
        // Test against local Ganache instance
        val balance = web3Service.getWalletBalance("0x...")
        assertNotNull(balance)
    }
}
```

## Deployment

### Local Development

```bash
# Start with Web2 mode (default)
./gradlew bootRun

# Start with Web3 mode
WEB3_MODE=web3 ./gradlew bootRun

# Start with Hybrid mode
WEB3_MODE=hybrid ./gradlew bootRun
```

### Docker

```dockerfile
# Set Web3 mode via environment variable
ENV WEB3_MODE=hybrid
ENV ETHEREUM_RPC_URL=https://eth-mainnet.g.alchemy.com/v2/YOUR_KEY
```

### Kubernetes

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: web3-config
data:
  WEB3_MODE: "hybrid"
  ETHEREUM_RPC_URL: "https://eth-mainnet.g.alchemy.com/v2/YOUR_KEY"
```

## Troubleshooting

### Signature Verification Fails

1. Check message format matches exactly
2. Verify address is in correct format (0x...)
3. Ensure signature is valid hex string
4. Check nonce hasn't expired

### RPC Connection Issues

1. Verify RPC URL is correct
2. Check API key is valid
3. Ensure network is supported
4. Check rate limits on RPC provider

### Gas Estimation Errors

1. Verify contract address is valid
2. Check contract implements required functions
3. Ensure sufficient balance for gas
4. Verify network is correct

## References

- [SIWE Specification (EIP-4361)](https://eips.ethereum.org/EIPS/eip-4361)
- [Web3j Documentation](https://docs.web3j.io/)
- [Ethereum JSON-RPC API](https://ethereum.org/en/developers/docs/apis/json-rpc/)
- [MetaMask Documentation](https://docs.metamask.io/)
- [WalletConnect Documentation](https://docs.walletconnect.com/)
