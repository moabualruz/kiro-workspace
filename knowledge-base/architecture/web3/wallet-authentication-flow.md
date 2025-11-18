# Wallet Authentication Flow (SIWE)

## Overview

This guide covers implementing wallet-based authentication using Sign-In with Ethereum (SIWE) and related standards for Web3 applications.

## Sign-In with Ethereum (SIWE)

### What is SIWE?

SIWE (EIP-4361) is a standard for wallet-based authentication that:

- Uses wallet signatures for authentication
- Eliminates need for passwords
- Provides cryptographic proof of ownership
- Enables cross-platform authentication
- Supports message signing standards

### SIWE Message Format

```
example.com wants you to sign in with your Ethereum account:
0x1234567890123456789012345678901234567890

URI: https://example.com
Version: 1
Chain ID: 1
Nonce: 32891756
Issued At: 2024-01-15T09:30:01.000Z
Expiration Time: 2024-01-15T10:30:01.000Z
Not Before: 2024-01-15T09:00:00.000Z
Request ID: some-unique-id
Resources:
- https://example.com/terms
- https://example.com/privacy
```

## Implementation

### Backend Setup (Kotlin/Spring Boot)

```kotlin
// Kotlin example using siwe4j library
import com.example.siwe.SiweMessage
import com.example.siwe.SiweException
import org.web3j.crypto.Keys
import org.web3j.crypto.Sign
import java.time.Instant

class SiweAuthService {
    fun generateMessage(
        address: String,
        domain: String,
        chainId: Long,
        nonce: String
    ): String {
        val message = SiweMessage(
            domain = domain,
            address = address,
            statement = "$domain wants you to sign in with your Ethereum account",
            uri = "https://$domain",
            version = "1",
            chainId = chainId,
            nonce = nonce,
            issuedAt = Instant.now(),
            expirationTime = Instant.now().plusSeconds(3600),
            notBefore = Instant.now()
        )
        return message.toMessage()
    }
    
    fun verifySignature(
        message: String,
        signature: String,
        expectedAddress: String
    ): Boolean {
        try {
            val siweMessage = SiweMessage.fromMessage(message)
            
            // Verify message hasn't expired
            if (siweMessage.expirationTime != null && 
                Instant.now().isAfter(siweMessage.expirationTime)) {
                return false
            }
            
            // Verify nonce (check against stored nonce)
            // ... nonce verification ...
            
            // Recover address from signature
            val recoveredAddress = recoverAddress(message, signature)
            
            return recoveredAddress.equals(expectedAddress, ignoreCase = true)
        } catch (e: SiweException) {
            return false
        }
    }
    
    private fun recoverAddress(message: String, signature: String): String {
        val messageHash = hashMessage(message)
        val signatureData = Sign.SignatureData(
            signature.substring(0, 2).toByte(),
            signature.substring(2, 66).hexToByteArray(),
            signature.substring(66, 130).hexToByteArray()
        )
        
        val publicKey = Sign.signedMessageHashToKey(messageHash, signatureData)
        return Keys.getAddress(publicKey)
    }
    
    private fun hashMessage(message: String): ByteArray {
        val prefix = "\u0019Ethereum Signed Message:\n"
        val prefixedMessage = prefix + message.length + message
        return org.web3j.utils.Numeric.hexStringToByteArray(
            org.web3j.crypto.Hash.sha3(prefixedMessage.toByteArray())
        )
    }
}
```

### Frontend Setup (Flutter)

```dart
// Flutter example using web3dart and siwe packages
import 'package:web3dart/web3dart.dart';
import 'package:siwe/siwe.dart';
import 'package:walletconnect_flutter_v2/walletconnect_flutter_v2.dart';

class SiweAuthProvider extends ChangeNotifier {
  late Web3Client _web3Client;
  late WalletConnectV2 _walletConnect;
  String? _userAddress;
  String? _sessionToken;
  
  Future<void> initializeWalletConnect() async {
    _walletConnect = WalletConnectV2(
      projectId: 'YOUR_PROJECT_ID',
      relayUrl: 'wss://relay.walletconnect.com',
      metadata: const PairingMetadata(
        name: 'My App',
        description: 'My Web3 App',
        url: 'https://example.com',
        icons: ['https://example.com/logo.png'],
      ),
    );
    
    await _walletConnect.init();
  }
  
  Future<void> connectWallet() async {
    try {
      final session = await _walletConnect.connect(
        requiredNamespaces: {
          'eip155': RequiredNamespace(
            methods: ['eth_sendTransaction', 'eth_signMessage'],
            chains: ['eip155:1'],
            events: ['chainChanged', 'accountsChanged'],
          ),
        },
      );
      
      _userAddress = session.getAccounts().first.split(':').last;
      notifyListeners();
    } catch (e) {
      print('Connection failed: $e');
    }
  }
  
  Future<String?> requestSignIn() async {
    if (_userAddress == null) {
      throw Exception('Wallet not connected');
    }
    
    // Request message from backend
    final messageResponse = await http.post(
      Uri.parse('https://api.example.com/auth/message'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'address': _userAddress,
        'domain': 'example.com',
        'chainId': 1,
      }),
    );
    
    final message = jsonDecode(messageResponse.body)['message'];
    
    // Sign message with wallet
    final signature = await _walletConnect.request(
      topic: _walletConnect.sessions.first.topic,
      chainId: 'eip155:1',
      request: SessionRequestParams(
        method: 'personal_sign',
        params: [
          message,
          _userAddress,
        ],
      ),
    );
    
    // Verify signature on backend
    final verifyResponse = await http.post(
      Uri.parse('https://api.example.com/auth/verify'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'address': _userAddress,
        'message': message,
        'signature': signature,
      }),
    );
    
    if (verifyResponse.statusCode == 200) {
      _sessionToken = jsonDecode(verifyResponse.body)['token'];
      notifyListeners();
      return _sessionToken;
    }
    
    return null;
  }
  
  Future<void> disconnectWallet() async {
    await _walletConnect.disconnect();
    _userAddress = null;
    _sessionToken = null;
    notifyListeners();
  }
}
```

## Authentication Flow

### Step-by-Step Flow

```
1. User clicks "Connect Wallet"
   ↓
2. Frontend initiates wallet connection (MetaMask, WalletConnect, etc.)
   ↓
3. User approves connection in wallet
   ↓
4. Frontend requests authentication message from backend
   ↓
5. Backend generates SIWE message with:
   - User's address
   - Domain
   - Nonce (random, stored in session)
   - Expiration time
   - Chain ID
   ↓
6. Frontend displays message to user
   ↓
7. User signs message in wallet
   ↓
8. Frontend sends signed message to backend
   ↓
9. Backend verifies:
   - Signature is valid
   - Address matches
   - Nonce hasn't been used
   - Message hasn't expired
   ↓
10. Backend creates session/JWT token
    ↓
11. Frontend stores token and uses for API requests
```

## Session Management

### JWT Token Generation

```kotlin
// Kotlin example
import io.jsonwebtoken.Jwts
import io.jsonwebtoken.SignatureAlgorithm
import java.util.*

class JwtTokenService(private val secret: String) {
    fun generateToken(address: String, expirationMinutes: Long = 60): String {
        val now = Date()
        val expirationDate = Date(now.time + expirationMinutes * 60 * 1000)
        
        return Jwts.builder()
            .setSubject(address)
            .setIssuedAt(now)
            .setExpiration(expirationDate)
            .claim("address", address)
            .signWith(SignatureAlgorithm.HS512, secret)
            .compact()
    }
    
    fun validateToken(token: String): String? {
        return try {
            val claims = Jwts.parser()
                .setSigningKey(secret)
                .parseClaimsJws(token)
                .body
            
            claims.subject
        } catch (e: Exception) {
            null
        }
    }
}
```

### Nonce Management

```kotlin
// Kotlin example
import java.security.SecureRandom
import java.util.concurrent.ConcurrentHashMap

class NonceService {
    private val usedNonces = ConcurrentHashMap<String, Long>()
    private val random = SecureRandom()
    
    fun generateNonce(): String {
        val bytes = ByteArray(32)
        random.nextBytes(bytes)
        return bytes.joinToString("") { "%02x".format(it) }
    }
    
    fun validateNonce(nonce: String): Boolean {
        if (usedNonces.containsKey(nonce)) {
            return false // Nonce already used
        }
        
        usedNonces[nonce] = System.currentTimeMillis()
        
        // Clean up old nonces (older than 1 hour)
        val oneHourAgo = System.currentTimeMillis() - 3600000
        usedNonces.entries.removeIf { it.value < oneHourAgo }
        
        return true
    }
}
```

## Supported Wallets

### MetaMask

```javascript
// JavaScript example
if (window.ethereum) {
    const accounts = await window.ethereum.request({
        method: 'eth_requestAccounts'
    });
    
    const signature = await window.ethereum.request({
        method: 'personal_sign',
        params: [message, accounts[0]]
    });
}
```

### WalletConnect

```dart
// Flutter example
final session = await walletConnect.connect();
final signature = await walletConnect.request(
    topic: session.topic,
    chainId: 'eip155:1',
    request: SessionRequestParams(
        method: 'personal_sign',
        params: [message, address]
    )
);
```

### Ledger

```javascript
// JavaScript example
const transport = await TransportWebUSB.create();
const eth = new Eth(transport);
const signature = await eth.signPersonalMessage(
    derivationPath,
    Buffer.from(message)
);
```

## Security Considerations

### 1. Nonce Validation

```kotlin
// Always validate nonce
fun verifySignIn(address: String, message: String, signature: String): Boolean {
    val siweMessage = SiweMessage.fromMessage(message)
    
    // Verify nonce hasn't been used
    if (!nonceService.validateNonce(siweMessage.nonce)) {
        return false
    }
    
    // Verify signature
    return siweAuthService.verifySignature(message, signature, address)
}
```

### 2. Message Expiration

```kotlin
// Check message expiration
if (siweMessage.expirationTime != null && 
    Instant.now().isAfter(siweMessage.expirationTime)) {
    throw AuthenticationException("Message expired")
}
```

### 3. Domain Verification

```kotlin
// Verify domain matches
if (siweMessage.domain != expectedDomain) {
    throw AuthenticationException("Domain mismatch")
}
```

### 4. Chain ID Verification

```kotlin
// Verify chain ID
if (siweMessage.chainId != expectedChainId) {
    throw AuthenticationException("Chain ID mismatch")
}
```

## Best Practices

1. **Always verify signatures**: Never trust unsigned messages
2. **Use nonces**: Prevent replay attacks
3. **Set expiration times**: Messages should expire quickly
4. **Validate domain**: Ensure domain matches
5. **Store securely**: Keep JWT tokens secure
6. **Use HTTPS**: Always use encrypted connections
7. **Implement rate limiting**: Prevent brute force attacks
8. **Log authentication events**: Track login attempts
9. **Support multiple wallets**: Don't lock users to one wallet
10. **Handle disconnections**: Gracefully handle wallet disconnections

## References

- [EIP-4361: Sign-In with Ethereum](https://eips.ethereum.org/EIPS/eip-4361)
- [SIWE Documentation](https://login.xyz/)
- [WalletConnect Documentation](https://docs.walletconnect.com/)
- [Web3.js Personal Sign](https://docs.web3js.org/api/web3-eth-personal/function/sign)
