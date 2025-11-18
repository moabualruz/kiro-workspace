# IPFS Integration for Decentralized Storage

## Overview

This guide covers integrating IPFS (InterPlanetary File System) for decentralized, content-addressed file storage in Web3 applications.

## IPFS Fundamentals

### What is IPFS?

IPFS is a peer-to-peer file system that:

- Uses content addressing (hash-based) instead of location addressing
- Enables decentralized file storage and retrieval
- Provides censorship resistance
- Ensures data integrity through cryptographic hashing
- Supports permanent storage through pinning

### Key Concepts

**Content Addressing**:

- Files are identified by their content hash (IPFS hash)
- Same content always produces same hash
- Enables deduplication and verification

**Pinning**:

- Ensures files remain available on the network
- Pinning services keep files permanently stored
- Essential for production applications

**Gateways**:

- HTTP interfaces to access IPFS content
- Allow browsers to retrieve IPFS files
- Can be public or private

## IPFS Pinning Services

### Pinata

**Overview**: Leading IPFS pinning service with developer-friendly API

**Features**:

- Easy file uploads via API or web UI
- Automatic pinning and replication
- CDN integration for fast retrieval
- Private IPFS gateways
- Analytics and monitoring
- Flexible pricing plans

**Pricing**:

- Free: 500 files, 1GB storage
- Picnic: $20/month, unlimited files, 1TB storage
- Fiesta: $100/month, unlimited files, 5TB storage

**Integration**:

```kotlin
// Kotlin example using Pinata API
class PinataService(private val apiKey: String, private val apiSecret: String) {
    private val client = OkHttpClient()
    
    suspend fun uploadFile(file: File): String {
        val requestBody = MultipartBody.Builder()
            .setType(MultipartBody.FORM)
            .addFormDataPart("file", file.name, file.asRequestBody())
            .build()
        
        val request = Request.Builder()
            .url("https://api.pinata.cloud/pinning/pinFileToIPFS")
            .addHeader("pinata_api_key", apiKey)
            .addHeader("pinata_secret_api_key", apiSecret)
            .post(requestBody)
            .build()
        
        val response = client.newCall(request).execute()
        val json = JSONObject(response.body?.string() ?: "{}")
        return json.getString("IpfsHash")
    }
    
    suspend fun uploadJson(data: Map<String, Any>): String {
        val json = JSONObject(data)
        val requestBody = RequestBody.create(
            MediaType.parse("application/json"),
            json.toString()
        )
        
        val request = Request.Builder()
            .url("https://api.pinata.cloud/pinning/pinJSONToIPFS")
            .addHeader("pinata_api_key", apiKey)
            .addHeader("pinata_secret_api_key", apiSecret)
            .post(requestBody)
            .build()
        
        val response = client.newCall(request).execute()
        val responseJson = JSONObject(response.body?.string() ?: "{}")
        return responseJson.getString("IpfsHash")
    }
}
```

### NFT.Storage (Now Pinata-Backed)

**Overview**: Specialized service for NFT metadata storage

**Features**:

- Free tier with generous limits
- Automatic Filecoin backup
- NFT-optimized metadata handling
- Simple API
- Migration path to Pinata

**Note**: NFT.Storage classic uploads ended June 30, 2024. Use Pinata for new projects.

### Arweave

**Overview**: Alternative permanent storage solution

**Features**:

- Permanent storage (one-time payment)
- Blockchain-based verification
- Different pricing model
- Growing ecosystem

**Use Cases**:

- Permanent NFT metadata
- Historical data archival
- Immutable records

## NFT Metadata Storage

### Metadata Structure

```json
{
  "name": "My NFT",
  "description": "A unique digital asset",
  "image": "ipfs://QmXxxx...",
  "attributes": [
    {
      "trait_type": "Rarity",
      "value": "Rare"
    },
    {
      "trait_type": "Level",
      "value": "5"
    }
  ],
  "external_url": "https://example.com/nft/1"
}
```

### Best Practices for NFT Data

1. **Use IPFS for Images**:
   - Store images on IPFS
   - Reference via `ipfs://` URIs
   - Enables decentralized hosting

2. **Metadata Structure**:
   - Follow OpenSea metadata standards
   - Include all relevant attributes
   - Use consistent naming

3. **Pinning Strategy**:
   - Pin metadata immediately after creation
   - Pin images before minting
   - Verify pinning status

4. **Backup Strategy**:
   - Use multiple pinning services
   - Consider Arweave for permanent backup
   - Monitor pinning status

### Implementation Example

```kotlin
// Kotlin example for NFT metadata
data class NFTMetadata(
    val name: String,
    val description: String,
    val imageHash: String,
    val attributes: List<Attribute>
)

data class Attribute(
    val traitType: String,
    val value: String
)

class NFTMetadataService(private val pinata: PinataService) {
    suspend fun uploadNFTMetadata(
        nft: NFTMetadata,
        imageFile: File
    ): String {
        // Upload image first
        val imageHash = pinata.uploadFile(imageFile)
        
        // Create metadata JSON
        val metadata = mapOf(
            "name" to nft.name,
            "description" to nft.description,
            "image" to "ipfs://$imageHash",
            "attributes" to nft.attributes.map { attr ->
                mapOf(
                    "trait_type" to attr.traitType,
                    "value" to attr.value
                )
            }
        )
        
        // Upload metadata
        return pinata.uploadJson(metadata)
    }
}
```

## IPFS Gateway Access

### Public Gateways

```
https://ipfs.io/ipfs/{hash}
https://gateway.pinata.cloud/ipfs/{hash}
https://cloudflare-ipfs.com/ipfs/{hash}
https://dweb.link/ipfs/{hash}
```

### Private Gateways

**Pinata Private Gateway**:

```
https://{subdomain}.mypinata.cloud/ipfs/{hash}
```

**Benefits**:

- Faster retrieval
- Better reliability
- Rate limiting control
- Analytics

### Gateway Selection

```kotlin
// Kotlin example
class IPFSGatewayManager {
    private val gateways = listOf(
        "https://gateway.pinata.cloud/ipfs",
        "https://cloudflare-ipfs.com/ipfs",
        "https://dweb.link/ipfs"
    )
    
    fun getUrl(hash: String, preferredGateway: Int = 0): String {
        val gateway = gateways.getOrElse(preferredGateway) { gateways[0] }
        return "$gateway/$hash"
    }
    
    suspend fun getWithFallback(hash: String): ByteArray? {
        for (gateway in gateways) {
            try {
                val url = "$gateway/$hash"
                val response = httpClient.get(url)
                if (response.status.isSuccess()) {
                    return response.body()
                }
            } catch (e: Exception) {
                // Try next gateway
                continue
            }
        }
        return null
    }
}
```

## Smart Contract Integration

### Storing IPFS Hashes On-Chain

```solidity
// Solidity example
pragma solidity ^0.8.0;

contract IPFSStorage {
    struct Document {
        string ipfsHash;
        address owner;
        uint256 timestamp;
    }
    
    mapping(uint256 => Document) public documents;
    uint256 public documentCount;
    
    event DocumentStored(
        uint256 indexed documentId,
        string ipfsHash,
        address indexed owner
    );
    
    function storeDocument(string memory _ipfsHash) public {
        documents[documentCount] = Document({
            ipfsHash: _ipfsHash,
            owner: msg.sender,
            timestamp: block.timestamp
        });
        
        emit DocumentStored(documentCount, _ipfsHash, msg.sender);
        documentCount++;
    }
    
    function getDocument(uint256 _id) public view returns (Document memory) {
        return documents[_id];
    }
}
```

### NFT Contract with IPFS Metadata

```solidity
// Solidity example
pragma solidity ^0.8.0;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";

contract IPFSNFTs is ERC721 {
    mapping(uint256 => string) private tokenURIs;
    uint256 private tokenCounter;
    
    constructor() ERC721("IPFS NFTs", "IPFSNFT") {}
    
    function mintNFT(string memory _ipfsHash) public returns (uint256) {
        uint256 tokenId = tokenCounter;
        _safeMint(msg.sender, tokenId);
        tokenURIs[tokenId] = _ipfsHash;
        tokenCounter++;
        return tokenId;
    }
    
    function tokenURI(uint256 tokenId) 
        public 
        view 
        override 
        returns (string memory) 
    {
        require(_exists(tokenId), "Token does not exist");
        return string(abi.encodePacked(
            "ipfs://",
            tokenURIs[tokenId]
        ));
    }
}
```

## Pinning Management

### Monitoring Pinning Status

```kotlin
// Kotlin example
class PinningMonitor(private val pinata: PinataService) {
    suspend fun checkPinStatus(hash: String): PinStatus {
        val response = httpClient.get(
            "https://api.pinata.cloud/data/pinList?hashContains=$hash"
        )
        val json = JSONObject(response.body?.string() ?: "{}")
        val rows = json.getJSONArray("rows")
        
        return if (rows.length() > 0) {
            val pin = rows.getJSONObject(0)
            PinStatus(
                hash = pin.getString("ipfs_pin_hash"),
                status = pin.getString("status"),
                size = pin.getLong("size"),
                datePinned = pin.getString("date_pinned")
            )
        } else {
            PinStatus(hash = hash, status = "NOT_PINNED")
        }
    }
    
    suspend fun ensurePinned(hash: String): Boolean {
        val status = checkPinStatus(hash)
        return status.status == "pinned"
    }
}

data class PinStatus(
    val hash: String,
    val status: String,
    val size: Long = 0,
    val datePinned: String = ""
)
```

### Automatic Pinning Strategy

```kotlin
// Kotlin example
class AutoPinningService(
    private val pinata: PinataService,
    private val monitor: PinningMonitor
) {
    suspend fun uploadAndPin(file: File): String {
        // Upload file
        val hash = pinata.uploadFile(file)
        
        // Verify pinning
        var attempts = 0
        while (attempts < 5) {
            if (monitor.ensurePinned(hash)) {
                return hash
            }
            attempts++
            delay(1000) // Wait 1 second before retry
        }
        
        throw PinningFailedException("Failed to pin $hash after 5 attempts")
    }
    
    suspend fun uploadWithBackup(
        file: File,
        backupService: PinataService
    ): String {
        // Upload to primary service
        val hash = uploadAndPin(file)
        
        // Backup to secondary service
        try {
            backupService.uploadFile(file)
        } catch (e: Exception) {
            // Log but don't fail
            logger.warn("Backup pinning failed for $hash", e)
        }
        
        return hash
    }
}
```

## Performance Optimization

### Caching Strategy

```kotlin
// Kotlin example
class IPFSCache(
    private val gateway: IPFSGatewayManager,
    private val cacheDir: File
) {
    private val cache = mutableMapOf<String, ByteArray>()
    
    suspend fun get(hash: String): ByteArray? {
        // Check memory cache
        cache[hash]?.let { return it }
        
        // Check disk cache
        val cacheFile = File(cacheDir, hash)
        if (cacheFile.exists()) {
            return cacheFile.readBytes().also { cache[hash] = it }
        }
        
        // Fetch from gateway
        val data = gateway.getWithFallback(hash) ?: return null
        
        // Cache locally
        cache[hash] = data
        cacheFile.writeBytes(data)
        
        return data
    }
}
```

### Batch Operations

```kotlin
// Kotlin example
class BatchIPFSUploader(private val pinata: PinataService) {
    suspend fun uploadBatch(files: List<File>): List<String> {
        return files.map { file ->
            async { pinata.uploadFile(file) }
        }.awaitAll()
    }
}
```

## Best Practices

1. **Always Pin Important Data**: Use pinning services for production
2. **Verify Hashes**: Ensure data integrity
3. **Use Multiple Gateways**: Improve reliability
4. **Monitor Pinning Status**: Track pinned files
5. **Implement Caching**: Reduce gateway load
6. **Backup Strategy**: Consider multiple pinning services
7. **Test Retrieval**: Verify files are accessible
8. **Document Hashes**: Track all stored content
9. **Plan for Growth**: Monitor storage usage
10. **Stay Updated**: Follow IPFS developments

## References

- [IPFS Best Practices for NFT Data](https://docs.ipfs.tech/how-to/best-practices-for-nft-data/)
- [Pinata Documentation](https://docs.pinata.cloud/)
- [IPFS Fundamentals](https://docs.ipfs.tech/)
- [OpenSea Metadata Standards](https://docs.opensea.io/docs/metadata-standards)
