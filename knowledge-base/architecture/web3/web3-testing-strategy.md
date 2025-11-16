# Web3 Testing Strategy

## Overview

This guide covers comprehensive testing strategies for Web3 applications using Hardhat, Foundry, and Ganache.

## Testing Tools Comparison

| Feature | Hardhat | Foundry | Ganache |
|---------|---------|---------|---------|
| **Language** | JavaScript/TypeScript | Rust | JavaScript |
| **Test Language** | JavaScript/TypeScript | Solidity | JavaScript |
| **Speed** | Medium | Fast | Medium |
| **Debugging** | Excellent | Good | Good |
| **Gas Reporting** | Yes | Yes | Yes |
| **Forking** | Yes | Yes | Yes |
| **Fuzz Testing** | No | Yes | No |
| **Formal Verification** | No | No | No |

## Hardhat Testing

### Setup

```javascript
// hardhat.config.js
module.exports = {
  solidity: "0.8.19",
  networks: {
    hardhat: {
      chainId: 1337,
      forking: {
        enabled: process.env.FORKING === "true",
        url: `https://eth-mainnet.g.alchemy.com/v2/${process.env.ALCHEMY_KEY}`
      }
    }
  },
  gasReporter: {
    enabled: true,
    currency: "USD"
  }
};
```

### Unit Tests

```javascript
// test/MyContract.test.js
const { expect } = require("chai");
const { ethers } = require("hardhat");

describe("MyContract", function () {
  let myContract;
  let owner, addr1, addr2;
  
  beforeEach(async function () {
    [owner, addr1, addr2] = await ethers.getSigners();
    
    const MyContract = await ethers.getContractFactory("MyContract");
    myContract = await MyContract.deploy();
    await myContract.deployed();
  });
  
  describe("Deployment", function () {
    it("Should set the right owner", async function () {
      expect(await myContract.owner()).to.equal(owner.address);
    });
  });
  
  describe("Transactions", function () {
    it("Should transfer tokens correctly", async function () {
      const amount = ethers.utils.parseEther("1.0");
      
      await expect(
        myContract.transfer(addr1.address, amount)
      ).to.changeTokenBalance(myContract, addr1, amount);
    });
    
    it("Should revert on insufficient balance", async function () {
      const amount = ethers.utils.parseEther("1000.0");
      
      await expect(
        myContract.connect(addr1).transfer(addr2.address, amount)
      ).to.be.revertedWith("Insufficient balance");
    });
  });
});
```

### Integration Tests

```javascript
// test/integration/Swap.test.js
describe("Swap Integration", function () {
  let uniswap, token, weth;
  
  beforeEach(async function () {
    // Deploy or get existing contracts
    uniswap = await ethers.getContractAt("IUniswapV2Router", UNISWAP_ADDRESS);
    token = await ethers.getContractAt("IERC20", TOKEN_ADDRESS);
    weth = await ethers.getContractAt("IERC20", WETH_ADDRESS);
  });
  
  it("Should swap tokens correctly", async function () {
    const amountIn = ethers.utils.parseEther("1.0");
    
    // Approve token
    await token.approve(uniswap.address, amountIn);
    
    // Perform swap
    const tx = await uniswap.swapExactTokensForTokens(
      amountIn,
      0,
      [token.address, weth.address],
      owner.address,
      Math.floor(Date.now() / 1000) + 60
    );
    
    // Verify results
    const wethBalance = await weth.balanceOf(owner.address);
    expect(wethBalance).to.be.gt(0);
  });
});
```

### Forking Tests

```javascript
// test/fork/Mainnet.test.js
describe("Mainnet Fork Tests", function () {
  beforeEach(async function () {
    // Fork mainnet at specific block
    await network.provider.request({
      method: "hardhat_reset",
      params: [{
        forking: {
          jsonRpcUrl: `https://eth-mainnet.g.alchemy.com/v2/${process.env.ALCHEMY_KEY}`,
          blockNumber: 17000000
        }
      }]
    });
  });
  
  it("Should interact with mainnet contracts", async function () {
    const dai = await ethers.getContractAt("IERC20", DAI_ADDRESS);
    const balance = await dai.balanceOf(WHALE_ADDRESS);
    
    expect(balance).to.be.gt(0);
  });
});
```

## Foundry Testing

### Setup

```toml
# foundry.toml
[profile.default]
src = "src"
out = "out"
libs = ["lib"]
solc = "0.8.19"

[profile.default.fuzz]
runs = 256
max_test_rejects = 65536

[profile.default.invariant]
runs = 256
depth = 15
fail_on_revert = false
```

### Unit Tests

```solidity
// test/MyContract.t.sol
pragma solidity ^0.8.19;

import "forge-std/Test.sol";
import "../src/MyContract.sol";

contract MyContractTest is Test {
    MyContract public myContract;
    address public owner;
    address public user;
    
    function setUp() public {
        owner = address(this);
        user = address(0x1);
        myContract = new MyContract();
    }
    
    function test_Transfer() public {
        uint256 amount = 1 ether;
        
        vm.prank(user);
        myContract.transfer(owner, amount);
        
        assertEq(myContract.balanceOf(owner), amount);
    }
    
    function test_RevertOnInsufficientBalance() public {
        uint256 amount = 1000 ether;
        
        vm.prank(user);
        vm.expectRevert("Insufficient balance");
        myContract.transfer(owner, amount);
    }
}
```

### Fuzz Tests

```solidity
// test/Fuzz.t.sol
pragma solidity ^0.8.19;

import "forge-std/Test.sol";
import "../src/MyContract.sol";

contract FuzzTest is Test {
    MyContract public myContract;
    
    function setUp() public {
        myContract = new MyContract();
    }
    
    function testFuzz_Transfer(uint256 amount) public {
        vm.assume(amount > 0 && amount <= 1000 ether);
        
        myContract.transfer(address(0x1), amount);
        assertEq(myContract.balanceOf(address(0x1)), amount);
    }
    
    function testFuzz_AdditionCommutative(uint256 a, uint256 b) public {
        assertEq(a + b, b + a);
    }
}
```

### Invariant Tests

```solidity
// test/Invariant.t.sol
pragma solidity ^0.8.19;

import "forge-std/Test.sol";
import "../src/MyContract.sol";

contract InvariantTest is Test {
    MyContract public myContract;
    
    function setUp() public {
        myContract = new MyContract();
    }
    
    function invariant_BalanceNeverNegative() public {
        assertGe(myContract.totalBalance(), 0);
    }
    
    function invariant_SupplyConsistent() public {
        uint256 totalSupply = myContract.totalSupply();
        uint256 sumOfBalances = 0;
        
        // Sum all balances
        for (uint i = 0; i < myContract.holderCount(); i++) {
            sumOfBalances += myContract.balanceOf(myContract.holders(i));
        }
        
        assertEq(totalSupply, sumOfBalances);
    }
}
```

## Ganache Testing

### Local Blockchain Setup

```bash
# Start Ganache
ganache-cli \
  --deterministic \
  --accounts 10 \
  --host-name 0.0.0.0 \
  --port 8545 \
  --network-id 5777
```

### Testing with Ganache

```javascript
// test/ganache.test.js
const Web3 = require('web3');
const web3 = new Web3('http://localhost:8545');

describe("Ganache Tests", function () {
  let accounts;
  let contract;
  
  before(async function () {
    accounts = await web3.eth.getAccounts();
    
    // Deploy contract
    const MyContract = require('../build/contracts/MyContract.json');
    contract = new web3.eth.Contract(MyContract.abi);
    
    const deployed = await contract.deploy({
      data: MyContract.bytecode
    }).send({
      from: accounts[0],
      gas: 3000000
    });
    
    contract = deployed;
  });
  
  it("Should transfer tokens", async function () {
    const amount = web3.utils.toWei('1', 'ether');
    
    await contract.methods.transfer(accounts[1], amount)
      .send({ from: accounts[0] });
    
    const balance = await contract.methods.balanceOf(accounts[1]).call();
    assert.equal(balance, amount);
  });
});
```

## Test Coverage

### Hardhat Coverage

```bash
npx hardhat coverage
```

### Foundry Coverage

```bash
forge coverage
```

### Coverage Report

```
File                    | % Stmts | % Branch | % Funcs | % Lines |
------------------------|---------|----------|---------|---------|
src/MyContract.sol      |   95.2  |   88.5   |   100   |   94.1  |
```

## Performance Testing

### Gas Profiling

```javascript
// test/gas.test.js
describe("Gas Profiling", function () {
  it("Should measure gas usage", async function () {
    const tx = await myContract.transfer(addr1.address, amount);
    const receipt = await tx.wait();
    
    console.log(`Gas used: ${receipt.gasUsed}`);
    console.log(`Gas price: ${receipt.effectiveGasPrice}`);
    console.log(`Total cost: ${receipt.gasUsed * receipt.effectiveGasPrice}`);
  });
});
```

### Load Testing

```javascript
// test/load.test.js
describe("Load Testing", function () {
  it("Should handle multiple transactions", async function () {
    const promises = [];
    
    for (let i = 0; i < 100; i++) {
      promises.push(
        myContract.transfer(
          ethers.Wallet.createRandom().address,
          ethers.utils.parseEther("0.1")
        )
      );
    }
    
    const results = await Promise.all(promises);
    expect(results).to.have.lengthOf(100);
  });
});
```

## Security Testing

### Reentrancy Testing

```solidity
// test/security/Reentrancy.t.sol
pragma solidity ^0.8.19;

import "forge-std/Test.sol";
import "../src/Vulnerable.sol";

contract ReentrancyAttack {
    Vulnerable public target;
    
    constructor(address _target) {
        target = Vulnerable(_target);
    }
    
    receive() external payable {
        if (address(target).balance >= 1 ether) {
            target.withdraw();
        }
    }
}

contract ReentrancyTest is Test {
    Vulnerable public vulnerable;
    ReentrancyAttack public attacker;
    
    function test_ReentrancyProtection() public {
        vulnerable = new Vulnerable();
        attacker = new ReentrancyAttack(address(vulnerable));
        
        // This should revert due to reentrancy guard
        vm.expectRevert("Reentrancy detected");
        attacker.attack();
    }
}
```

## Best Practices

1. **Test Early and Often**: Write tests as you develop
2. **Aim for High Coverage**: Target 90%+ code coverage
3. **Test Edge Cases**: Include boundary conditions
4. **Use Descriptive Names**: Make test purposes clear
5. **Isolate Tests**: Each test should be independent
6. **Mock External Calls**: Use mocks for external dependencies
7. **Test Error Cases**: Verify error handling
8. **Performance Test**: Monitor gas usage
9. **Security Test**: Test for common vulnerabilities
10. **Automate Testing**: Use CI/CD for automated testing

## CI/CD Integration

### GitHub Actions

```yaml
# .github/workflows/test.yml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    
    steps:
      - uses: actions/checkout@v3
      
      - name: Install dependencies
        run: npm install
      
      - name: Run tests
        run: npm test
      
      - name: Generate coverage
        run: npm run coverage
      
      - name: Upload coverage
        uses: codecov/codecov-action@v3
```

## References

- [Hardhat Testing Documentation](https://hardhat.org/hardhat-runner/docs/guides/test)
- [Foundry Book](https://book.getfoundry.sh/)
- [Ganache Documentation](https://trufflesuite.com/docs/ganache/)
- [Chai Assertion Library](https://www.chaijs.com/)
- [Ethers.js Testing](https://docs.ethers.org/v6/getting-started/)
