# Private Key Management Best Practices

## Overview

This guide covers secure private key management strategies for Web3 applications, from development to production.

## Key Management Hierarchy

### Development Environment

**Use Case**: Local development and testing

**Approach**:

- Use test accounts with no real funds
- Store keys in `.env` files (never commit)
- Use Hardhat's built-in accounts
- Use Ganache for local testing

**Example**:

```bash
# .env (never commit)
PRIVATE_KEY=0x1234567890123456789012345678901234567890123456789012345678901234
```

### Testnet Environment

**Use Case**: Testing on public testnets (Sepolia, Goerli)

**Approach**:

- Use dedicated testnet accounts
- Store keys in environment variables
- Use CI/CD secrets management
- Rotate keys regularly

**Example**:

```bash
# GitHub Actions secrets
TESTNET_PRIVATE_KEY=0x...
```

### Production Environment

**Use Case**: Mainnet operations

**Approach**:

- Use Hardware Security Modules (HSM)
- Use cloud key management services
- Implement multi-signature schemes
- Never store keys in code or environment variables

## Key Storage Methods

### 1. Hardware Wallets

**Best for**: High-value transactions, long-term storage

**Options**:

- Ledger Nano S/X
- Trezor
- KeepKey

**Advantages**:

- Private keys never leave device
- Immune to software attacks
- User-controlled
- Widely supported

**Disadvantages**:

- Requires physical device
- Slower for automated transactions
- Not suitable for server-side operations

**Implementation**:

```kotlin
// Kotlin example using Ledger
import com.ledger.lib.LedgerJavaSDK

class LedgerKeyManager {
    fun signTransaction(tx: Transaction): String {
        val ledger = LedgerJavaSDK()
        val signature = ledger.signTransaction(
            derivationPath = "m/44'/60'/0'/0/0",
            transaction = tx
        )
        return signature
    }
}
```

### 2. Hardware Security Modules (HSM)

**Best for**: Enterprise, high-security requirements

**Options**:

- AWS CloudHSM
- Azure Dedicated HSM
- Thales Luna HSM
- YubiHSM

**Advantages**:

- FIPS 140-2 certified
- Tamper-resistant
- Audit trails
- Enterprise support

**Disadvantages**:

- Expensive
- Complex setup
- Vendor lock-in

**Implementation**:

```kotlin
// Kotlin example using AWS CloudHSM
import software.amazon.awssdk.services.cloudhsmv2.CloudHsmV2Client
import software.amazon.awssdk.services.cloudhsmv2.model.*

class CloudHSMKeyManager {
    private val hsmClient = CloudHsmV2Client.builder().build()
    
    fun signTransaction(tx: Transaction): String {
        // Use HSM to sign transaction
        // Private key never leaves HSM
        return "0x..." // signature
    }
}
```

### 3. Key Management Services (KMS)

**Best for**: Cloud-native applications

**Options**:

- AWS KMS
- Google Cloud KMS
- Azure Key Vault
- HashiCorp Vault

**Advantages**:

- Managed service
- Automatic rotation
- Audit logging
- Access control

**Disadvantages**:

- Cloud provider dependency
- Potential latency
- Cost per operation

**Implementation**:

```kotlin
// Kotlin example using AWS KMS
import software.amazon.awssdk.services.kms.KmsClient
import software.amazon.awssdk.services.kms.model.*

class AwsKmsKeyManager(private val keyId: String) {
    private val kmsClient = KmsClient.builder().build()
    
    fun signTransaction(tx: Transaction): String {
        val messageDigest = MessageDigest.getInstance("SHA-256")
        val txHash = messageDigest.digest(tx.toByteArray())
        
        val signRequest = SignRequest.builder()
            .keyId(keyId)
            .message(SdkBytes.fromByteArray(txHash))
            .signingAlgorithm(SigningAlgorithmSpec.ECDSA_SHA_256)
            .build()
        
        val signResponse = kmsClient.sign(signRequest)
        return signResponse.signature().asUtf8String()
    }
}
```

### 4. Encrypted Local Storage

**Best for**: Development, testing

**Approach**:

- Encrypt keys with strong password
- Use AES-256 encryption
- Store encrypted keys in secure location
- Decrypt only when needed

**Implementation**:

```kotlin
// Kotlin example
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.SecretKeySpec
import java.security.SecureRandom
import java.util.Base64

class EncryptedKeyStore(private val password: String) {
    private val cipher = Cipher.getInstance("AES")
    
    fun encryptKey(privateKey: String): String {
        val key = deriveKeyFromPassword(password)
        cipher.init(Cipher.ENCRYPT_MODE, key)
        val encryptedBytes = cipher.doFinal(privateKey.toByteArray())
        return Base64.getEncoder().encodeToString(encryptedBytes)
    }
    
    fun decryptKey(encryptedKey: String): String {
        val key = deriveKeyFromPassword(password)
        cipher.init(Cipher.DECRYPT_MODE, key)
        val decodedBytes = Base64.getDecoder().decode(encryptedKey)
        val decryptedBytes = cipher.doFinal(decodedBytes)
        return String(decryptedBytes)
    }
    
    private fun deriveKeyFromPassword(password: String): SecretKey {
        val salt = ByteArray(16)
        SecureRandom().nextBytes(salt)
        
        val factory = javax.crypto.SecretKeyFactory.getInstance("PBKDF2WithHmacSHA256")
        val spec = javax.crypto.spec.PBEKeySpec(
            password.toCharArray(),
            salt,
            65536,
            256
        )
        val tmp = factory.generateSecret(spec)
        return SecretKeySpec(tmp.encoded, 0, tmp.encoded.size, "AES")
    }
}
```

### 5. Multi-Signature Wallets

**Best for**: Shared control, governance

**Options**:

- Gnosis Safe
- Multisig.org
- Argent

**Advantages**:

- Distributed control
- Requires multiple approvals
- Reduces single point of failure
- Transparent governance

**Disadvantages**:

- Slower transactions
- Higher gas costs
- Coordination required

**Implementation**:

```solidity
// Solidity example
pragma solidity ^0.8.0;

contract MultiSigWallet {
    address[] public owners;
    uint public requiredSignatures;
    
    mapping(bytes32 => mapping(address => bool)) public confirmations;
    mapping(bytes32 => bool) public executed;
    
    function submitTransaction(
        address to,
        uint value,
        bytes memory data
    ) public {
        bytes32 txHash = keccak256(abi.encodePacked(to, value, data));
        confirmations[txHash][msg.sender] = true;
        
        if (getConfirmationCount(txHash) >= requiredSignatures) {
            executeTransaction(to, value, data);
            executed[txHash] = true;
        }
    }
    
    function getConfirmationCount(bytes32 txHash) public view returns (uint) {
        uint count = 0;
        for (uint i = 0; i < owners.length; i++) {
            if (confirmations[txHash][owners[i]]) {
                count++;
            }
        }
        return count;
    }
}
```

## Key Rotation

### Rotation Strategy

```kotlin
// Kotlin example
class KeyRotationService(
    private val kmsClient: KmsClient,
    private val database: Database
) {
    suspend fun rotateKey(oldKeyId: String): String {
        // Generate new key
        val newKeyId = kmsClient.createKey()
        
        // Re-encrypt all data with new key
        val allData = database.getAllEncryptedData()
        for (data in allData) {
            val decrypted = kmsClient.decrypt(data.encryptedValue, oldKeyId)
            val reEncrypted = kmsClient.encrypt(decrypted, newKeyId)
            database.updateEncryptedData(data.id, reEncrypted)
        }
        
        // Disable old key
        kmsClient.disableKey(oldKeyId)
        
        // Log rotation
        logger.info("Key rotated from $oldKeyId to $newKeyId")
        
        return newKeyId
    }
}
```

### Rotation Schedule

- **Development**: No rotation needed
- **Testnet**: Rotate monthly
- **Production**: Rotate quarterly or after security incidents

## Access Control

### Role-Based Access

```kotlin
// Kotlin example
enum class KeyAccessRole {
    ADMIN,           // Full access
    SIGNER,          // Can sign transactions
    AUDITOR,         // Read-only access
    OPERATOR         // Limited operations
}

class KeyAccessControl {
    private val permissions = mutableMapOf<String, Set<KeyAccessRole>>()
    
    fun grantAccess(userId: String, role: KeyAccessRole) {
        permissions.getOrPut(userId) { mutableSetOf() }.add(role)
    }
    
    fun canSign(userId: String): Boolean {
        return permissions[userId]?.contains(KeyAccessRole.SIGNER) == true ||
               permissions[userId]?.contains(KeyAccessRole.ADMIN) == true
    }
    
    fun canAudit(userId: String): Boolean {
        return permissions[userId]?.contains(KeyAccessRole.AUDITOR) == true ||
               permissions[userId]?.contains(KeyAccessRole.ADMIN) == true
    }
}
```

## Audit Logging

### Comprehensive Logging

```kotlin
// Kotlin example
data class KeyAccessLog(
    val timestamp: Instant,
    val userId: String,
    val action: String,
    val keyId: String,
    val result: String,
    val ipAddress: String
)

class KeyAuditLogger {
    fun logKeyAccess(
        userId: String,
        action: String,
        keyId: String,
        result: String,
        ipAddress: String
    ) {
        val log = KeyAccessLog(
            timestamp = Instant.now(),
            userId = userId,
            action = action,
            keyId = keyId,
            result = result,
            ipAddress = ipAddress
        )
        
        // Store in immutable log
        database.insertAuditLog(log)
        
        // Alert on suspicious activity
        if (action == "SIGN" && result == "FAILED") {
            alertService.sendAlert("Failed signing attempt by $userId")
        }
    }
}
```

## Disaster Recovery

### Backup Strategy

```kotlin
// Kotlin example
class KeyBackupService(
    private val primaryKms: KmsClient,
    private val backupKms: KmsClient
) {
    suspend fun backupKey(keyId: String) {
        // Export key from primary KMS
        val keyMaterial = primaryKms.exportKey(keyId)
        
        // Encrypt with backup KMS
        val encryptedBackup = backupKms.encrypt(keyMaterial)
        
        // Store in secure location
        backupStorage.store(keyId, encryptedBackup)
        
        logger.info("Key $keyId backed up successfully")
    }
    
    suspend fun restoreKey(keyId: String): String {
        // Retrieve encrypted backup
        val encryptedBackup = backupStorage.retrieve(keyId)
        
        // Decrypt with backup KMS
        val keyMaterial = backupKms.decrypt(encryptedBackup)
        
        // Import into primary KMS
        val restoredKeyId = primaryKms.importKey(keyMaterial)
        
        logger.info("Key $keyId restored as $restoredKeyId")
        
        return restoredKeyId
    }
}
```

## Security Checklist

- [ ] Never commit private keys to version control
- [ ] Use environment variables for development keys
- [ ] Use HSM or KMS for production keys
- [ ] Implement multi-signature for high-value operations
- [ ] Rotate keys regularly
- [ ] Implement comprehensive audit logging
- [ ] Use role-based access control
- [ ] Encrypt keys at rest
- [ ] Use HTTPS for all key operations
- [ ] Implement rate limiting on key operations
- [ ] Monitor for suspicious activity
- [ ] Have disaster recovery plan
- [ ] Test key recovery procedures
- [ ] Document key management procedures
- [ ] Train team on key security

## References

- [BNB Chain Security Best Practices](https://www.bnbchain.org/en/blog/best-practices-for-security-in-web3)
- [Zokyo Private Key Management](https://zokyo.io/blog/safeguarding-private-keys-best-practices-for-web3-wallet-security/)
- [QuickNode Encrypted Secrets Guide](https://www.quicknode.com/guides/web3-fundamentals-security/security/secure-private-keys-with-encrypted-secrets)
- [AWS CloudHSM Documentation](https://docs.aws.amazon.com/cloudhsm/)
- [HashiCorp Vault Documentation](https://www.vaultproject.io/docs)
