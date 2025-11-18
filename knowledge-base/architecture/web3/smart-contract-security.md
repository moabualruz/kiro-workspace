# Smart Contract Security Best Practices

## Overview

This guide covers security best practices and audit checklists for Solidity smart contracts to prevent vulnerabilities and ensure production-ready code.

## Common Vulnerabilities

### 1. Reentrancy

**Description**: Attacker calls back into contract before state is updated

**Example Vulnerability**:

```solidity
// VULNERABLE
function withdraw(uint amount) public {
    require(balances[msg.sender] >= amount);
    (bool success, ) = msg.sender.call{value: amount}("");
    require(success);
    balances[msg.sender] -= amount; // State updated AFTER call
}
```

**Fix - Checks-Effects-Interactions Pattern**:

```solidity
// SECURE
function withdraw(uint amount) public {
    require(balances[msg.sender] >= amount);
    balances[msg.sender] -= amount; // Update state FIRST
    (bool success, ) = msg.sender.call{value: amount}("");
    require(success);
}
```

**Prevention**:

- Update state before external calls
- Use ReentrancyGuard from OpenZeppelin
- Implement mutex locks
- Use pull over push pattern

### 2. Integer Overflow/Underflow

**Description**: Integer values wrap around at boundaries

**Example Vulnerability** (Solidity < 0.8.0):

```solidity
// VULNERABLE (pre-0.8.0)
uint8 x = 255;
x++; // Wraps to 0
```

**Fix - Use Solidity 0.8.0+**:

```solidity
// SECURE (0.8.0+)
pragma solidity ^0.8.0;
uint8 x = 255;
x++; // Reverts with overflow error
```

**Prevention**:

- Use Solidity 0.8.0 or higher
- Use SafeMath library for older versions
- Validate input ranges
- Use checked arithmetic

### 3. Access Control Vulnerabilities

**Description**: Missing or incorrect permission checks

**Example Vulnerability**:

```solidity
// VULNERABLE
function transferOwnership(address newOwner) public {
    owner = newOwner; // No access control!
}
```

**Fix - Use Access Control**:

```solidity
// SECURE
function transferOwnership(address newOwner) public onlyOwner {
    owner = newOwner;
}

modifier onlyOwner() {
    require(msg.sender == owner, "Not owner");
    _;
}
```

**Prevention**:

- Use OpenZeppelin AccessControl
- Implement role-based permissions
- Check msg.sender in sensitive functions
- Use modifiers for access control

### 4. Front-Running

**Description**: Attacker sees pending transaction and places their own first

**Example Vulnerability**:

```solidity
// VULNERABLE
function buyToken(uint price) public {
    require(msg.value >= price);
    // Attacker can see this transaction and front-run it
}
```

**Prevention**:

- Use commit-reveal scheme
- Implement slippage protection
- Use private mempools
- Use MEV-resistant protocols

### 5. Timestamp Dependence

**Description**: Relying on block.timestamp for critical logic

**Example Vulnerability**:

```solidity
// VULNERABLE
function isExpired() public view returns (bool) {
    return block.timestamp > deadline; // Miners can manipulate
}
```

**Prevention**:

- Use block.number instead of timestamp
- Accept timestamp variance
- Don't use for critical logic
- Use oracle for external time

### 6. Delegatecall Vulnerabilities

**Description**: Delegatecall executes code in caller's context

**Example Vulnerability**:

```solidity
// VULNERABLE
function delegateCall(address target, bytes memory data) public {
    target.delegatecall(data); // Arbitrary code execution!
}
```

**Prevention**:

- Validate delegatecall targets
- Use proxy patterns carefully
- Implement access control
- Audit delegatecall usage

### 7. Unchecked External Calls

**Description**: Not checking return values of external calls

**Example Vulnerability**:

```solidity
// VULNERABLE
function transfer(address to, uint amount) public {
    token.transfer(to, amount); // Ignoring return value!
}
```

**Fix**:

```solidity
// SECURE
function transfer(address to, uint amount) public {
    require(token.transfer(to, amount), "Transfer failed");
}
```

### 8. Gas Limit Denial of Service

**Description**: Operations that consume unbounded gas

**Example Vulnerability**:

```solidity
// VULNERABLE
function distribute() public {
    for (uint i = 0; i < recipients.length; i++) {
        recipients[i].transfer(amount); // Unbounded loop
    }
}
```

**Prevention**:

- Limit loop iterations
- Use pull over push pattern
- Implement batch operations
- Monitor gas usage

## Security Audit Checklist

### Pre-Audit Preparation

- [ ] Code is well-documented with comments
- [ ] All functions have clear purposes
- [ ] Error messages are descriptive
- [ ] Code follows style guide
- [ ] No debug code or console logs
- [ ] All imports are necessary
- [ ] Version pragma is specific (not ^)

### Code Quality Review

- [ ] No unused variables or functions
- [ ] No dead code paths
- [ ] Consistent naming conventions
- [ ] Functions are reasonably sized
- [ ] Complex logic is broken down
- [ ] Comments explain "why" not "what"
- [ ] No magic numbers (use constants)

### Security Vulnerability Checks

- [ ] No reentrancy vulnerabilities
- [ ] No integer overflow/underflow
- [ ] Access control properly implemented
- [ ] No front-running vulnerabilities
- [ ] No timestamp dependence
- [ ] Delegatecall usage is safe
- [ ] External calls are checked
- [ ] No unbounded loops
- [ ] No delegatecall to untrusted contracts
- [ ] No selfdestruct vulnerabilities

### Functional Testing

- [ ] All functions tested
- [ ] Edge cases covered
- [ ] Error conditions tested
- [ ] State transitions verified
- [ ] Events emitted correctly
- [ ] Return values correct
- [ ] Gas usage acceptable

### Economic Model Analysis

- [ ] No economic exploits
- [ ] Incentives aligned
- [ ] No flash loan attacks
- [ ] Price oracle manipulation resistant
- [ ] No arbitrage opportunities
- [ ] Slippage protection implemented

### External Dependencies

- [ ] All external contracts audited
- [ ] Dependencies are trusted
- [ ] Version pinning used
- [ ] No deprecated functions
- [ ] No known vulnerabilities
- [ ] License compatibility checked

### Governance and Upgradeability

- [ ] Upgrade mechanism is secure
- [ ] Admin functions protected
- [ ] Timelock implemented
- [ ] Emergency pause available
- [ ] Governance is decentralized
- [ ] Upgrade path documented

## Security Best Practices

### 1. Use Established Patterns

```solidity
// Use OpenZeppelin contracts
import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/security/ReentrancyGuard.sol";

contract MyToken is ERC20, Ownable, ReentrancyGuard {
    // Implementation
}
```

### 2. Implement Checks-Effects-Interactions

```solidity
// Pattern: Checks → Effects → Interactions
function withdraw(uint amount) public nonReentrant {
    // Checks
    require(balances[msg.sender] >= amount, "Insufficient balance");
    
    // Effects
    balances[msg.sender] -= amount;
    
    // Interactions
    (bool success, ) = msg.sender.call{value: amount}("");
    require(success, "Transfer failed");
}
```

### 3. Use Events for Logging

```solidity
event Withdrawal(address indexed user, uint amount);

function withdraw(uint amount) public {
    // ... validation ...
    balances[msg.sender] -= amount;
    emit Withdrawal(msg.sender, amount);
}
```

### 4. Implement Access Control

```solidity
import "@openzeppelin/contracts/access/AccessControl.sol";

contract MyContract is AccessControl {
    bytes32 public constant ADMIN_ROLE = keccak256("ADMIN_ROLE");
    
    constructor() {
        _grantRole(ADMIN_ROLE, msg.sender);
    }
    
    function adminFunction() public onlyRole(ADMIN_ROLE) {
        // Only admins can call
    }
}
```

### 5. Use SafeMath (for Solidity < 0.8.0)

```solidity
import "@openzeppelin/contracts/utils/math/SafeMath.sol";

contract MyContract {
    using SafeMath for uint256;
    
    function add(uint a, uint b) public pure returns (uint) {
        return a.add(b); // Safe addition
    }
}
```

### 6. Implement Slippage Protection

```solidity
function swap(
    uint amountIn,
    uint minAmountOut
) public returns (uint amountOut) {
    amountOut = getAmountOut(amountIn);
    require(amountOut >= minAmountOut, "Slippage exceeded");
    // ... perform swap ...
}
```

### 7. Use Pull Over Push Pattern

```solidity
// VULNERABLE - Push pattern
function distribute() public {
    for (uint i = 0; i < recipients.length; i++) {
        recipients[i].transfer(amount); // Can fail
    }
}

// SECURE - Pull pattern
mapping(address => uint) public balances;

function withdraw() public {
    uint amount = balances[msg.sender];
    balances[msg.sender] = 0;
    (bool success, ) = msg.sender.call{value: amount}("");
    require(success);
}
```

### 8. Implement Emergency Pause

```solidity
bool public paused;

modifier whenNotPaused() {
    require(!paused, "Contract is paused");
    _;
}

function pause() public onlyOwner {
    paused = true;
}

function unpause() public onlyOwner {
    paused = false;
}

function transfer(address to, uint amount) public whenNotPaused {
    // ... transfer logic ...
}
```

## Testing Strategy

### Unit Tests

```solidity
// Foundry example
pragma solidity ^0.8.0;

import "forge-std/Test.sol";
import "../src/MyContract.sol";

contract MyContractTest is Test {
    MyContract public myContract;
    
    function setUp() public {
        myContract = new MyContract();
    }
    
    function testWithdraw() public {
        // Arrange
        uint amount = 100 ether;
        
        // Act
        myContract.withdraw(amount);
        
        // Assert
        assertEq(myContract.balances(address(this)), 0);
    }
    
    function testWithdrawInsufficientBalance() public {
        vm.expectRevert("Insufficient balance");
        myContract.withdraw(1000 ether);
    }
}
```

### Fuzz Testing

```solidity
// Foundry fuzz test
function testWithdrawFuzz(uint amount) public {
    vm.assume(amount > 0 && amount <= 1000 ether);
    
    // Test with random amounts
    myContract.withdraw(amount);
    assertEq(myContract.balances(address(this)), 0);
}
```

### Invariant Testing

```solidity
// Foundry invariant test
function invariant_balanceNeverNegative() public {
    assertGe(myContract.totalBalance(), 0);
}
```

## Formal Verification

### Using Certora

```
// Certora specification
rule balanceAlwaysNonNegative {
    env e;
    address user;
    assert balances[user] >= 0;
}
```

### Using Mythril

```bash
mythril analyze MyContract.sol --solv 0.8.0
```

## Post-Audit Best Practices

- [ ] Address all audit findings
- [ ] Implement fixes and re-test
- [ ] Get second audit if critical issues
- [ ] Document all changes
- [ ] Plan gradual rollout
- [ ] Monitor after deployment
- [ ] Have incident response plan
- [ ] Keep audit report accessible

## References

- [Quantstamp Audit Readiness Guide](https://quantstamp.com/audit-readiness-guide)
- [Chainlink Smart Contract Security](https://chain.link/education-hub/how-to-audit-smart-contract)
- [OpenZeppelin Contracts](https://docs.openzeppelin.com/contracts/)
- [Solidity Security Considerations](https://docs.soliditylang.org/en/latest/security-considerations.html)
- [CertiK Security Checklists](https://www.certik.com/resources/blog/clarity-best-practices-and-checklist)
