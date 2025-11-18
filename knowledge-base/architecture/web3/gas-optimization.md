# Solidity Gas Optimization Techniques

## Overview

This guide covers practical gas optimization techniques for Solidity smart contracts to reduce transaction costs while maintaining security and functionality.

## Gas Cost Fundamentals

### EVM Operations Cost

| Operation | Gas Cost |
|-----------|----------|
| **SSTORE** (storage write) | 20,000 (cold), 2,900 (warm) |
| **SLOAD** (storage read) | 2,100 (cold), 100 (warm) |
| **MSTORE** (memory write) | 3 |
| **MLOAD** (memory read) | 3 |
| **ADD/SUB** | 3 |
| **MUL/DIV** | 5 |
| **CALL** | 700 (cold), 100 (warm) |
| **CREATE** | 32,000 |
| **SELFDESTRUCT** | 5,000 |

### Key Insight

Storage operations are the most expensive. Optimize storage access first.

## Optimization Techniques

### 1. Storage Optimization

**Problem**: Each storage slot costs 20,000 gas to write

**Solution**: Pack variables into single slots

```solidity
// INEFFICIENT - Uses 3 storage slots
contract Inefficient {
    uint256 public a;
    uint256 public b;
    uint256 public c;
}

// EFFICIENT - Uses 1 storage slot
contract Efficient {
    uint64 public a;
    uint64 public b;
    uint64 public c;
    uint64 public d;
}
```

**Packing Strategy**:

```solidity
// EFFICIENT - Optimal packing
contract OptimalPacking {
    // Slot 0: 32 bytes
    address public owner;           // 20 bytes
    uint8 public status;            // 1 byte
    bool public active;             // 1 byte
    uint8 public version;           // 1 byte
    // 9 bytes unused
    
    // Slot 1: 32 bytes
    uint256 public balance;         // 32 bytes
    
    // Slot 2: 32 bytes
    uint128 public amount1;         // 16 bytes
    uint128 public amount2;         // 16 bytes
}
```

### 2. Use Mappings Over Arrays

**Problem**: Arrays require iteration and have higher access costs

**Solution**: Use mappings for lookups

```solidity
// INEFFICIENT - Array iteration
contract Inefficient {
    address[] public users;
    
    function isUser(address user) public view returns (bool) {
        for (uint i = 0; i < users.length; i++) {
            if (users[i] == user) return true;
        }
        return false;
    }
}

// EFFICIENT - Mapping lookup
contract Efficient {
    mapping(address => bool) public isUser;
    
    function addUser(address user) public {
        isUser[user] = true;
    }
}
```

### 3. Use Immutable and Constant

**Problem**: Reading state variables costs gas

**Solution**: Use immutable for values set once, constant for compile-time values

```solidity
// INEFFICIENT
contract Inefficient {
    address public owner;
    
    constructor(address _owner) {
        owner = _owner;
    }
}

// EFFICIENT
contract Efficient {
    address public immutable owner;
    
    constructor(address _owner) {
        owner = _owner;
    }
}

// MOST EFFICIENT for compile-time constants
contract MostEfficient {
    address public constant OWNER = 0x1234...;
}
```

**Gas Savings**:

- `constant`: ~200 gas per read
- `immutable`: ~100 gas per read
- Regular state variable: ~2,100 gas per read

### 4. Avoid Unnecessary Storage Writes

**Problem**: Storage writes are expensive

**Solution**: Minimize state changes

```solidity
// INEFFICIENT - Multiple writes
function processData(uint[] calldata data) public {
    for (uint i = 0; i < data.length; i++) {
        counter++; // Storage write in loop!
    }
}

// EFFICIENT - Single write
function processData(uint[] calldata data) public {
    uint tempCounter = counter;
    for (uint i = 0; i < data.length; i++) {
        tempCounter++;
    }
    counter = tempCounter;
}
```

### 5. Use Calldata Over Memory

**Problem**: Memory operations cost gas

**Solution**: Use calldata for function parameters

```solidity
// INEFFICIENT - Copies to memory
function process(uint[] memory data) public {
    // data is copied to memory
}

// EFFICIENT - Uses calldata directly
function process(uint[] calldata data) public {
    // data stays in calldata
}
```

**Gas Savings**: ~3 gas per byte

### 6. Avoid Loops and Complex Computations

**Problem**: Loops consume gas per iteration

**Solution**: Minimize loop iterations

```solidity
// INEFFICIENT - Unbounded loop
function distribute(address[] memory recipients) public {
    for (uint i = 0; i < recipients.length; i++) {
        transfer(recipients[i], amount);
    }
}

// EFFICIENT - Batch operations
function distributeBatch(
    address[] calldata recipients,
    uint batchSize
) public {
    require(recipients.length <= batchSize, "Batch too large");
    for (uint i = 0; i < recipients.length; i++) {
        transfer(recipients[i], amount);
    }
}
```

### 7. Use Bit Shifting for Powers of 2

**Problem**: Multiplication and division are expensive

**Solution**: Use bit shifting for powers of 2

```solidity
// INEFFICIENT
uint result = value * 2;    // 5 gas
uint result = value / 2;    // 5 gas

// EFFICIENT
uint result = value << 1;   // 3 gas
uint result = value >> 1;   // 3 gas
```

### 8. Use Unchecked Arithmetic

**Problem**: Overflow checks cost gas (Solidity 0.8.0+)

**Solution**: Use unchecked for known-safe operations

```solidity
// INEFFICIENT - Checked arithmetic
function increment(uint counter) public pure returns (uint) {
    return counter + 1; // Checked
}

// EFFICIENT - Unchecked arithmetic
function increment(uint counter) public pure returns (uint) {
    unchecked {
        return counter + 1; // Not checked
    }
}
```

**Gas Savings**: ~100 gas per operation

### 9. Optimize Function Selectors

**Problem**: Function selector lookup costs gas

**Solution**: Order functions by frequency of use

```solidity
// EFFICIENT - Frequently called functions first
contract Optimized {
    function transfer(address to, uint amount) public { }
    function approve(address spender, uint amount) public { }
    function balanceOf(address account) public view returns (uint) { }
    function rareFunction() public { }
}
```

### 10. Use Assembly for Hot Paths

**Problem**: Solidity generates inefficient bytecode

**Solution**: Use inline assembly for critical paths

```solidity
// Solidity version
function add(uint a, uint b) public pure returns (uint) {
    return a + b;
}

// Assembly version (more efficient)
function addAssembly(uint a, uint b) public pure returns (uint result) {
    assembly {
        result := add(a, b)
    }
}
```

## Gas Optimization Checklist

### Storage

- [ ] Variables packed into minimal slots
- [ ] Mappings used instead of arrays for lookups
- [ ] Immutable used for constructor-set values
- [ ] Constants used for compile-time values
- [ ] Unnecessary state variables removed
- [ ] Storage reads minimized in loops

### Memory

- [ ] Calldata used instead of memory for parameters
- [ ] Memory allocations minimized
- [ ] Temporary variables used for repeated calculations
- [ ] Array copying avoided

### Computation

- [ ] Loops minimized or eliminated
- [ ] Complex calculations moved off-chain
- [ ] Bit shifting used for powers of 2
- [ ] Unchecked arithmetic used where safe
- [ ] Redundant calculations eliminated

### Functions

- [ ] Frequently called functions optimized
- [ ] External functions used instead of public where possible
- [ ] View/pure functions used correctly
- [ ] Function selectors optimized

### Contracts

- [ ] Unused imports removed
- [ ] Dead code eliminated
- [ ] Contract size minimized
- [ ] Libraries used for shared code

## Gas Profiling Tools

### Hardhat Gas Reporter

```javascript
// hardhat.config.js
module.exports = {
  gasReporter: {
    enabled: true,
    currency: 'USD',
    coinmarketcap: process.env.COINMARKETCAP_API_KEY
  }
};
```

### Foundry Gas Snapshots

```bash
forge snapshot
forge snapshot --diff
```

### Etherscan Gas Tracker

Monitor gas prices and trends on Etherscan.

## Layer 2 Gas Optimization

### Arbitrum Optimization

```solidity
// Optimize for Arbitrum's L2 gas model
contract ArbitrumOptimized {
    // Use calldata efficiently
    function process(bytes calldata data) public {
        // Calldata is cheaper on Arbitrum
    }
    
    // Minimize storage writes
    function batchUpdate(uint[] calldata values) public {
        uint temp;
        for (uint i = 0; i < values.length; i++) {
            temp += values[i];
        }
        totalValue = temp;
    }
}
```

### Polygon Optimization

```solidity
// Optimize for Polygon's gas model
contract PolygonOptimized {
    // Similar to Ethereum but with lower gas prices
    // Focus on reducing transaction count
    
    function batchOperations(
        address[] calldata recipients,
        uint[] calldata amounts
    ) public {
        require(recipients.length == amounts.length);
        for (uint i = 0; i < recipients.length; i++) {
            transfer(recipients[i], amounts[i]);
        }
    }
}
```

## Real-World Example

### Before Optimization

```solidity
contract Inefficient {
    address public owner;
    uint256 public totalSupply;
    uint256 public decimals;
    mapping(address => uint256) public balances;
    address[] public holders;
    
    function transfer(address to, uint256 amount) public {
        require(balances[msg.sender] >= amount);
        balances[msg.sender] -= amount;
        balances[to] += amount;
        
        // Check if holder
        bool isHolder = false;
        for (uint i = 0; i < holders.length; i++) {
            if (holders[i] == to) {
                isHolder = true;
                break;
            }
        }
        if (!isHolder) {
            holders.push(to);
        }
    }
}
```

**Gas Cost**: ~50,000 gas per transfer

### After Optimization

```solidity
contract Optimized {
    address public immutable owner;
    uint256 public immutable totalSupply;
    uint8 public constant decimals = 18;
    mapping(address => uint256) public balances;
    mapping(address => bool) public isHolder;
    
    constructor(address _owner, uint256 _totalSupply) {
        owner = _owner;
        totalSupply = _totalSupply;
    }
    
    function transfer(address to, uint256 amount) public {
        require(balances[msg.sender] >= amount);
        
        unchecked {
            balances[msg.sender] -= amount;
            balances[to] += amount;
        }
        
        if (!isHolder[to]) {
            isHolder[to] = true;
        }
    }
}
```

**Gas Cost**: ~25,000 gas per transfer (50% reduction)

## References

- [Gas Optimization Techniques - Medium](https://medium.com/@Iamvshl/gas-optimization-techniques-in-solidity-solidity-best-practices-d3631f997b81)
- [Solidity Gas Efficiency Tips - Cyfrin](https://www.cyfrin.io/blog/solidity-gas-efficiency-tips-tackle-rising-fees-base-other-l2)
- [Top 10 Gas Optimization Practices - Gate.io](https://www.gate.com/learn/articles/top-10-best-practices-for-gas-optimization-in-ethereum-smart-contracts/5433)
- [Advanced Gas Optimization - 101 Blockchains](https://101blockchains.com/top-solidity-gas-optimization-techniques/)
