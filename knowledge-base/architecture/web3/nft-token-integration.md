# NFT and Token Integration Patterns

## Overview

This guide covers implementing NFT (ERC-721, ERC-1155) and token (ERC-20) integration patterns in Web3 applications.

## ERC-20 Token Integration

### Token Standards

**ERC-20**: Fungible tokens (identical, interchangeable)

- Used for: Cryptocurrencies, utility tokens, governance tokens
- Standard functions: transfer, approve, balanceOf

**ERC-721**: Non-fungible tokens (unique, individual)

- Used for: Digital art, collectibles, ownership certificates
- Standard functions: mint, burn, transfer, ownerOf

**ERC-1155**: Multi-token standard (fungible and non-fungible)

- Used for: Gaming items, mixed collections
- Standard functions: mint, burn, transfer (batch operations)

### ERC-20 Implementation

```solidity
// Solidity example
pragma solidity ^0.8.0;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

contract MyToken is ERC20, Ownable {
    constructor(uint256 initialSupply) ERC20("My Token", "MTK") {
        _mint(msg.sender, initialSupply * 10 ** decimals());
    }
    
    function mint(address to, uint256 amount) public onlyOwner {
        _mint(to, amount);
    }
    
    function burn(uint256 amount) public {
        _burn(msg.sender, amount);
    }
}
```

### Token Interaction (Kotlin)

```kotlin
// Kotlin example
import org.web3j.abi.FunctionEncoder
import org.web3j.abi.TypeReference
import org.web3j.abi.datatypes.Address
import org.web3j.abi.datatypes.Function
import org.web3j.abi.datatypes.generated.Uint256
import org.web3j.protocol.Web3j
import org.web3j.tx.gas.DefaultGasProvider

class TokenService(
    private val web3j: Web3j,
    private val tokenAddress: String,
    private val credentials: Credentials
) {
    fun transfer(to: String, amount: BigInteger): String {
        val function = Function(
            "transfer",
            listOf(Address(to), Uint256(amount)),
            listOf(TypeReference.create(org.web3j.abi.datatypes.Bool::class.java))
        )
        
        val encodedFunction = FunctionEncoder.encode(function)
        
        val transaction = RawTransaction.createTransaction(
            web3j.ethGetTransactionCount(credentials.address, DefaultBlockParameterName.LATEST).send().transactionCount,
            BigInteger.valueOf(20000000000L),
            BigInteger.valueOf(100000L),
            tokenAddress,
            encodedFunction
        )
        
        val signedMessage = TransactionEncoder.signMessage(transaction, credentials)
        val hexValue = Numeric.toHexString(signedMessage)
        
        return web3j.ethSendRawTransaction(hexValue).send().transactionHash
    }
    
    fun balanceOf(address: String): BigInteger {
        val function = Function(
            "balanceOf",
            listOf(Address(address)),
            listOf(TypeReference.create(Uint256::class.java))
        )
        
        val encodedFunction = FunctionEncoder.encode(function)
        
        val response = web3j.ethCall(
            Transaction.createEthCallTransaction(credentials.address, tokenAddress, encodedFunction),
            DefaultBlockParameterName.LATEST
        ).send()
        
        val decodedResult = FunctionReturnDecoder.decode(
            response.value,
            function.outputParameters
        )
        
        return (decodedResult[0] as Uint256).value
    }
}
```

## ERC-721 NFT Integration

### NFT Implementation

```solidity
// Solidity example
pragma solidity ^0.8.0;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";
import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/utils/Counters.sol";

contract MyNFT is ERC721, Ownable {
    using Counters for Counters.Counter;
    Counters.Counter private tokenIdCounter;
    
    mapping(uint256 => string) private tokenURIs;
    
    constructor() ERC721("My NFT", "MNFT") {}
    
    function mint(address to, string memory uri) public onlyOwner returns (uint256) {
        uint256 tokenId = tokenIdCounter.current();
        tokenIdCounter.increment();
        
        _safeMint(to, tokenId);
        tokenURIs[tokenId] = uri;
        
        return tokenId;
    }
    
    function tokenURI(uint256 tokenId) 
        public 
        view 
        override 
        returns (string memory) 
    {
        require(_exists(tokenId), "Token does not exist");
        return tokenURIs[tokenId];
    }
    
    function burn(uint256 tokenId) public {
        require(ownerOf(tokenId) == msg.sender, "Not owner");
        _burn(tokenId);
    }
}
```

### NFT Minting (Kotlin)

```kotlin
// Kotlin example
class NFTService(
    private val web3j: Web3j,
    private val nftAddress: String,
    private val credentials: Credentials
) {
    suspend fun mintNFT(to: String, metadataUri: String): String {
        val function = Function(
            "mint",
            listOf(Address(to), org.web3j.abi.datatypes.Utf8String(metadataUri)),
            listOf(TypeReference.create(Uint256::class.java))
        )
        
        val encodedFunction = FunctionEncoder.encode(function)
        
        val transaction = RawTransaction.createTransaction(
            web3j.ethGetTransactionCount(credentials.address, DefaultBlockParameterName.LATEST).send().transactionCount,
            BigInteger.valueOf(20000000000L),
            BigInteger.valueOf(300000L),
            nftAddress,
            encodedFunction
        )
        
        val signedMessage = TransactionEncoder.signMessage(transaction, credentials)
        val hexValue = Numeric.toHexString(signedMessage)
        
        return web3j.ethSendRawTransaction(hexValue).send().transactionHash
    }
    
    suspend fun getNFTMetadata(tokenId: BigInteger): String {
        val function = Function(
            "tokenURI",
            listOf(Uint256(tokenId)),
            listOf(TypeReference.create(org.web3j.abi.datatypes.Utf8String::class.java))
        )
        
        val encodedFunction = FunctionEncoder.encode(function)
        
        val response = web3j.ethCall(
            Transaction.createEthCallTransaction(credentials.address, nftAddress, encodedFunction),
            DefaultBlockParameterName.LATEST
        ).send()
        
        val decodedResult = FunctionReturnDecoder.decode(
            response.value,
            function.outputParameters
        )
        
        return (decodedResult[0] as org.web3j.abi.datatypes.Utf8String).value
    }
}
```

## ERC-1155 Multi-Token Integration

### Multi-Token Implementation

```solidity
// Solidity example
pragma solidity ^0.8.0;

import "@openzeppelin/contracts/token/ERC1155/ERC1155.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

contract MyMultiToken is ERC1155, Ownable {
    mapping(uint256 => string) public tokenURIs;
    
    constructor() ERC1155("https://example.com/api/token/{id}.json") {}
    
    function mint(
        address to,
        uint256 id,
        uint256 amount,
        string memory uri
    ) public onlyOwner {
        _mint(to, id, amount, "");
        tokenURIs[id] = uri;
    }
    
    function mintBatch(
        address to,
        uint256[] memory ids,
        uint256[] memory amounts
    ) public onlyOwner {
        _mintBatch(to, ids, amounts, "");
    }
    
    function uri(uint256 id) 
        public 
        view 
        override 
        returns (string memory) 
    {
        return tokenURIs[id];
    }
}
```

## Token Swaps

### Uniswap V3 Integration

```kotlin
// Kotlin example
class UniswapService(
    private val web3j: Web3j,
    private val routerAddress: String,
    private val credentials: Credentials
) {
    suspend fun swapTokens(
        amountIn: BigInteger,
        amountOutMin: BigInteger,
        path: List<String>,
        to: String,
        deadline: Long
    ): String {
        val function = Function(
            "exactInputSingle",
            listOf(
                org.web3j.abi.datatypes.DynamicStruct(
                    org.web3j.abi.datatypes.Address(path[0]),
                    org.web3j.abi.datatypes.Address(path[1]),
                    Uint256(BigInteger.valueOf(3000)), // 0.3% fee
                    org.web3j.abi.datatypes.Address(to),
                    Uint256(BigInteger.valueOf(deadline)),
                    Uint256(amountIn),
                    Uint256(amountOutMin),
                    Uint256(BigInteger.ZERO)
                )
            ),
            listOf(TypeReference.create(Uint256::class.java))
        )
        
        val encodedFunction = FunctionEncoder.encode(function)
        
        val transaction = RawTransaction.createTransaction(
            web3j.ethGetTransactionCount(credentials.address, DefaultBlockParameterName.LATEST).send().transactionCount,
            BigInteger.valueOf(20000000000L),
            BigInteger.valueOf(500000L),
            routerAddress,
            encodedFunction
        )
        
        val signedMessage = TransactionEncoder.signMessage(transaction, credentials)
        val hexValue = Numeric.toHexString(signedMessage)
        
        return web3j.ethSendRawTransaction(hexValue).send().transactionHash
    }
}
```

## Liquidity Pools

### Providing Liquidity

```solidity
// Solidity example
pragma solidity ^0.8.0;

import "@uniswap/v3-core/contracts/interfaces/IUniswapV3Pool.sol";
import "@uniswap/v3-periphery/contracts/interfaces/INonfungiblePositionManager.sol";

contract LiquidityProvider {
    INonfungiblePositionManager public positionManager;
    
    constructor(address _positionManager) {
        positionManager = INonfungiblePositionManager(_positionManager);
    }
    
    function addLiquidity(
        address token0,
        address token1,
        uint24 fee,
        int24 tickLower,
        int24 tickUpper,
        uint256 amount0Desired,
        uint256 amount1Desired
    ) public returns (uint256 tokenId, uint128 liquidity, uint256 amount0, uint256 amount1) {
        return positionManager.mint(
            INonfungiblePositionManager.MintParams({
                token0: token0,
                token1: token1,
                fee: fee,
                tickLower: tickLower,
                tickUpper: tickUpper,
                amount0Desired: amount0Desired,
                amount1Desired: amount1Desired,
                amount0Min: 0,
                amount1Min: 0,
                recipient: msg.sender,
                deadline: block.timestamp + 60
            })
        );
    }
}
```

## Token Staking

### Staking Contract

```solidity
// Solidity example
pragma solidity ^0.8.0;

import "@openzeppelin/contracts/token/ERC20/IERC20.sol";

contract StakingPool {
    IERC20 public stakingToken;
    IERC20 public rewardToken;
    
    uint256 public rewardRate = 100; // 100 reward tokens per 1000 staked tokens per day
    
    mapping(address => uint256) public stakedAmount;
    mapping(address => uint256) public lastRewardTime;
    mapping(address => uint256) public rewards;
    
    event Staked(address indexed user, uint256 amount);
    event Unstaked(address indexed user, uint256 amount);
    event RewardClaimed(address indexed user, uint256 amount);
    
    constructor(address _stakingToken, address _rewardToken) {
        stakingToken = IERC20(_stakingToken);
        rewardToken = IERC20(_rewardToken);
    }
    
    function stake(uint256 amount) public {
        require(amount > 0, "Amount must be > 0");
        
        // Update rewards
        updateRewards(msg.sender);
        
        // Transfer tokens
        stakingToken.transferFrom(msg.sender, address(this), amount);
        
        // Update staked amount
        stakedAmount[msg.sender] += amount;
        
        emit Staked(msg.sender, amount);
    }
    
    function unstake(uint256 amount) public {
        require(stakedAmount[msg.sender] >= amount, "Insufficient staked amount");
        
        // Update rewards
        updateRewards(msg.sender);
        
        // Update staked amount
        stakedAmount[msg.sender] -= amount;
        
        // Transfer tokens back
        stakingToken.transfer(msg.sender, amount);
        
        emit Unstaked(msg.sender, amount);
    }
    
    function claimRewards() public {
        updateRewards(msg.sender);
        
        uint256 reward = rewards[msg.sender];
        require(reward > 0, "No rewards");
        
        rewards[msg.sender] = 0;
        rewardToken.transfer(msg.sender, reward);
        
        emit RewardClaimed(msg.sender, reward);
    }
    
    function updateRewards(address user) internal {
        uint256 timePassed = block.timestamp - lastRewardTime[user];
        uint256 reward = (stakedAmount[user] * rewardRate * timePassed) / (1000 * 1 days);
        
        rewards[user] += reward;
        lastRewardTime[user] = block.timestamp;
    }
}
```

## Best Practices

1. **Use OpenZeppelin Contracts**: Audited, standard implementations
2. **Implement Access Control**: Restrict sensitive functions
3. **Validate Inputs**: Check amounts and addresses
4. **Use Events**: Log all important state changes
5. **Test Thoroughly**: Test all token operations
6. **Monitor Gas**: Optimize for gas efficiency
7. **Handle Decimals**: Account for token decimals
8. **Implement Approvals**: Use approve/transferFrom pattern
9. **Plan for Upgrades**: Consider proxy patterns
10. **Document Clearly**: Explain token mechanics

## References

- [OpenZeppelin Token Contracts](https://docs.openzeppelin.com/contracts/4.x/tokens/)
- [ERC-20 Standard](https://eips.ethereum.org/EIPS/eip-20)
- [ERC-721 Standard](https://eips.ethereum.org/EIPS/eip-721)
- [ERC-1155 Standard](https://eips.ethereum.org/EIPS/eip-1155)
- [Uniswap V3 Documentation](https://docs.uniswap.org/contracts/v3/overview)
