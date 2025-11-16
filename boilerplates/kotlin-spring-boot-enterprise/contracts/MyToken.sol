// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/token/ERC20/extensions/ERC20Burnable.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

/**
 * MyToken - Example ERC-20 Token
 * 
 * A simple ERC-20 token implementation with minting and burning capabilities.
 * Deploy this contract to create your own token on Ethereum or compatible networks.
 * 
 * Usage:
 * 1. Deploy with initial supply
 * 2. Transfer tokens to users
 * 3. Users can approve spending allowances
 * 4. Approved spenders can transfer tokens on behalf of users
 */
contract MyToken is ERC20, ERC20Burnable, Ownable {
    /**
     * Constructor
     * @param initialSupply Initial token supply (will be multiplied by 10^decimals)
     */
    constructor(uint256 initialSupply) ERC20("MyToken", "MTK") Ownable(msg.sender) {
        _mint(msg.sender, initialSupply * 10 ** decimals());
    }
    
    /**
     * Mint new tokens (only owner)
     * @param to Recipient address
     * @param amount Amount to mint
     */
    function mint(address to, uint256 amount) public onlyOwner {
        _mint(to, amount);
    }
    
    /**
     * Burn tokens from caller's balance
     * @param amount Amount to burn
     */
    function burn(uint256 amount) public override {
        super.burn(amount);
    }
    
    /**
     * Burn tokens from another address (requires approval)
     * @param account Account to burn from
     * @param amount Amount to burn
     */
    function burnFrom(address account, uint256 amount) public override {
        super.burnFrom(account, amount);
    }
}
