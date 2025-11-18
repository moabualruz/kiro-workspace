# Blockchain Indexing and Querying

## Overview

This guide covers indexing and querying blockchain data using The Graph, Moralis, and other solutions for efficient data retrieval in Web3 applications.

## Indexing Solutions Comparison

| Solution | Type | Query Language | Cost | Decentralization |
|----------|------|----------------|------|-----------------|
| **The Graph** | Decentralized | GraphQL | GRT tokens | Yes |
| **Moralis** | Centralized | REST/GraphQL | Subscription | No |
| **Alchemy** | Centralized | REST | Subscription | No |
| **Covalent** | Centralized | REST | Subscription | No |
| **Subquery** | Decentralized | GraphQL | Tokens | Yes |

## The Graph

### What is The Graph?

The Graph is a decentralized indexing protocol that:

- Indexes blockchain data using subgraphs
- Provides GraphQL API for querying
- Uses GRT tokens for incentives
- Enables decentralized data access

### Subgraph Development

#### Project Structure

```
my-subgraph/
├── src/
│   └── mapping.ts          # Event handlers
├── subgraph.yaml           # Subgraph manifest
├── schema.graphql          # Data schema
└── abis/
    └── MyContract.json     # Contract ABI
```

#### Schema Definition

```graphql
# schema.graphql
type Transfer @entity {
  id: ID!
  from: Bytes!
  to: Bytes!
  value: BigInt!
  transactionHash: Bytes!
  blockNumber: BigInt!
  timestamp: BigInt!
}

type Account @entity {
  id: ID!
  address: Bytes!
  balance: BigInt!
  transfers: [Transfer!]! @derivedFrom(field: "from")
  receivedTransfers: [Transfer!]! @derivedFrom(field: "to")
}
```

#### Subgraph Manifest

```yaml
# subgraph.yaml
specVersion: 0.0.4
schema:
  file: ./schema.graphql
dataSources:
  - kind: ethereum
    name: MyContract
    network: mainnet
    source:
      address: "0x1234567890123456789012345678901234567890"
      abi: MyContract
      startBlock: 17000000
    mapping:
      kind: ethereum/events
      apiVersion: 0.0.6
      language: wasm/assemblyscript
      entities:
        - Transfer
        - Account
      abis:
        - name: MyContract
          file: ./abis/MyContract.json
      eventHandlers:
        - event: Transfer(indexed address,indexed address,uint256)
          handler: handleTransfer
      file: ./src/mapping.ts
```

#### Event Handlers

```typescript
// src/mapping.ts
import { Transfer } from "../generated/MyContract/MyContract"
import { Transfer as TransferEntity, Account } from "../generated/schema"
import { BigInt, Bytes } from "@graphprotocol/graph-ts"

export function handleTransfer(event: Transfer): void {
  // Create Transfer entity
  let transfer = new TransferEntity(event.transaction.hash.toHex() + "-" + event.logIndex.toString())
  transfer.from = event.params.from
  transfer.to = event.params.to
  transfer.value = event.params.value
  transfer.transactionHash = event.transaction.hash
  transfer.blockNumber = event.block.number
  transfer.timestamp = event.block.timestamp
  transfer.save()
  
  // Update sender account
  let fromAccount = Account.load(event.params.from.toHex())
  if (fromAccount == null) {
    fromAccount = new Account(event.params.from.toHex())
    fromAccount.address = event.params.from
    fromAccount.balance = BigInt.fromI32(0)
  }
  fromAccount.balance = fromAccount.balance.minus(event.params.value)
  fromAccount.save()
  
  // Update receiver account
  let toAccount = Account.load(event.params.to.toHex())
  if (toAccount == null) {
    toAccount = new Account(event.params.to.toHex())
    toAccount.address = event.params.to
    toAccount.balance = BigInt.fromI32(0)
  }
  toAccount.balance = toAccount.balance.plus(event.params.value)
  toAccount.save()
}
```

### Querying The Graph

#### GraphQL Queries

```graphql
# Query transfers for an account
query {
  transfers(
    first: 10
    where: { from: "0x1234..." }
    orderBy: timestamp
    orderDirection: desc
  ) {
    id
    from
    to
    value
    timestamp
  }
}

# Query account balances
query {
  accounts(
    first: 100
    orderBy: balance
    orderDirection: desc
  ) {
    id
    address
    balance
    transfers {
      value
      timestamp
    }
  }
}
```

#### Implementation

```kotlin
// Kotlin example using Apollo GraphQL client
import com.apollographql.apollo3.ApolloClient
import com.apollographql.apollo3.network.okHttpClient

class GraphClient {
    private val apolloClient = ApolloClient.Builder()
        .serverUrl("https://api.thegraph.com/subgraphs/name/user/my-subgraph")
        .okHttpClient(okHttpClient)
        .build()
    
    suspend fun getTransfers(address: String): List<Transfer> {
        val query = GetTransfersQuery(address = address)
        val response = apolloClient.query(query).execute()
        
        return response.data?.transfers?.map { transfer ->
            Transfer(
                id = transfer.id,
                from = transfer.from,
                to = transfer.to,
                value = transfer.value,
                timestamp = transfer.timestamp
            )
        } ?: emptyList()
    }
}
```

## Moralis

### Moralis API

Moralis provides REST and GraphQL APIs for blockchain data.

#### REST API

```kotlin
// Kotlin example using Moralis REST API
import okhttp3.OkHttpClient
import okhttp3.Request

class MoralisService(private val apiKey: String) {
    private val client = OkHttpClient()
    
    suspend fun getTokenTransfers(
        address: String,
        chain: String = "eth"
    ): List<TokenTransfer> {
        val url = "https://deep-index.moralis.io/api/v2/$address/erc20/transfers" +
                  "?chain=$chain&api_key=$apiKey"
        
        val request = Request.Builder()
            .url(url)
            .build()
        
        val response = client.newCall(request).execute()
        val json = JSONObject(response.body?.string() ?: "{}")
        
        return parseTransfers(json)
    }
    
    suspend fun getNFTTransfers(
        address: String,
        chain: String = "eth"
    ): List<NFTTransfer> {
        val url = "https://deep-index.moralis.io/api/v2/$address/nft/transfers" +
                  "?chain=$chain&api_key=$apiKey"
        
        val request = Request.Builder()
            .url(url)
            .build()
        
        val response = client.newCall(request).execute()
        val json = JSONObject(response.body?.string() ?: "{}")
        
        return parseNFTTransfers(json)
    }
}
```

#### GraphQL API

```graphql
# Moralis GraphQL query
query {
  ERC20Transfers(
    where: {
      from: "0x1234..."
    }
    limit: 10
  ) {
    id
    from
    to
    value
    tokenAddress
    transactionHash
  }
}
```

## Subgraph Deployment

### Deploy to The Graph

```bash
# Install Graph CLI
npm install -g @graphprotocol/graph-cli

# Initialize subgraph
graph init --studio my-subgraph

# Authenticate
graph auth --studio <ACCESS_TOKEN>

# Deploy
graph deploy --studio my-subgraph
```

### Hosted Service (Legacy)

```bash
# Deploy to hosted service
graph deploy --node https://api.thegraph.com/deploy/ \
  --ipfs https://api.thegraph.com/ipfs/ \
  user/my-subgraph
```

## Advanced Querying

### Aggregations

```graphql
# Get total transfers
query {
  transfers(first: 1000) {
    id
  }
}

# Get unique accounts
query {
  accounts(first: 1000) {
    id
    address
  }
}
```

### Filtering and Sorting

```graphql
# Filter by value range
query {
  transfers(
    where: {
      value_gte: "1000000000000000000"  # >= 1 token
      value_lte: "10000000000000000000" # <= 10 tokens
    }
  ) {
    id
    value
    timestamp
  }
}

# Sort by multiple fields
query {
  accounts(
    orderBy: balance
    orderDirection: desc
    first: 100
  ) {
    id
    balance
  }
}
```

### Pagination

```graphql
# Paginate results
query {
  transfers(
    first: 10
    skip: 20
    orderBy: timestamp
    orderDirection: desc
  ) {
    id
    timestamp
  }
}
```

## Real-Time Data

### Subscriptions

```graphql
# Subscribe to new transfers
subscription {
  transfers(
    where: { to: "0x1234..." }
  ) {
    id
    from
    to
    value
    timestamp
  }
}
```

### WebSocket Implementation

```kotlin
// Kotlin example
class GraphSubscriptionClient {
    private val webSocket = OkHttpClient()
        .newWebSocket(
            Request.Builder()
                .url("wss://api.thegraph.com/subgraphs/name/user/my-subgraph")
                .build(),
            object : WebSocketListener() {
                override fun onMessage(webSocket: WebSocket, text: String) {
                    val json = JSONObject(text)
                    handleSubscriptionMessage(json)
                }
            }
        )
    
    fun subscribe(query: String) {
        val message = JSONObject()
            .put("type", "start")
            .put("payload", JSONObject().put("query", query))
        
        webSocket.send(message.toString())
    }
}
```

## Performance Optimization

### Query Optimization

```graphql
# INEFFICIENT - Fetches too much data
query {
  transfers(first: 10000) {
    id
    from
    to
    value
    timestamp
  }
}

# EFFICIENT - Paginated with filters
query {
  transfers(
    first: 100
    skip: 0
    where: { timestamp_gte: 1700000000 }
    orderBy: timestamp
    orderDirection: desc
  ) {
    id
    from
    to
    value
    timestamp
  }
}
```

### Caching Strategy

```kotlin
// Kotlin example
class CachedGraphClient(
    private val graphClient: GraphClient,
    private val cache: Cache
) {
    suspend fun getTransfers(address: String): List<Transfer> {
        val cacheKey = "transfers:$address"
        
        // Check cache
        cache.get(cacheKey)?.let { return it }
        
        // Fetch from Graph
        val transfers = graphClient.getTransfers(address)
        
        // Cache for 5 minutes
        cache.set(cacheKey, transfers, 300)
        
        return transfers
    }
}
```

## Monitoring and Analytics

### Query Metrics

- Query latency
- Error rates
- Cache hit rates
- Data freshness

### Tools

- Grafana for dashboards
- Prometheus for metrics
- ELK stack for logs

## Best Practices

1. **Use Subgraphs for Complex Queries**: Offload computation to indexers
2. **Paginate Results**: Don't fetch all data at once
3. **Filter Early**: Use where clauses to reduce data
4. **Cache Results**: Reduce API calls
5. **Monitor Performance**: Track query metrics
6. **Use Appropriate Indexer**: Choose based on needs
7. **Test Queries**: Verify correctness
8. **Handle Errors**: Implement retry logic
9. **Update Subgraphs**: Keep schemas current
10. **Document Queries**: Explain complex queries

## References

- [The Graph Documentation](https://thegraph.com/docs/)
- [Moralis API Documentation](https://docs.moralis.io/)
- [GraphQL Best Practices](https://graphql.org/learn/best-practices/)
- [Subgraph Development Guide](https://thegraph.com/docs/en/developing/creating-a-subgraph/)
