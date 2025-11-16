// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";
import "@openzeppelin/contracts/token/ERC721/extensions/ERC721URIStorage.sol";
import "@openzeppelin/contracts/token/ERC721/extensions/ERC721Burnable.sol";
import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/utils/Counters.sol";

/**
 * MyNFT - Example ERC-721 Token (NFT)
 * 
 * A simple ERC-721 NFT implementation with URI storage and burning capabilities.
 * Deploy this contract to create your own NFT collection on Ethereum or compatible networks.
 * 
 * Usage:
 * 1. Deploy the contract
 * 2. Mint NFTs with metadata URIs (typically IPFS or HTTP URLs)
 * 3. Transfer NFTs between users
 * 4. Burn NFTs to remove them from circulation
 */
contract MyNFT is ERC721, ERC721URIStorage, ERC721Burnable, Ownable {
    using Counters for Counters.Counter;
    
    Counters.Counter private _tokenIdCounter;
    
    /**
     * Constructor
     */
    constructor() ERC721("MyNFT", "MNFT") Ownable(msg.sender) {}
    
    /**
     * Mint a new NFT
     * @param to Recipient address
     * @param uri Metadata URI (typically IPFS or HTTP URL)
     * @return tokenId The ID of the newly minted NFT
     */
    function mint(address to, string memory uri) public onlyOwner returns (uint256) {
        uint256 tokenId = _tokenIdCounter.current();
        _tokenIdCounter.increment();
        
        _safeMint(to, tokenId);
        _setTokenURI(tokenId, uri);
        
        return tokenId;
    }
    
    /**
     * Batch mint multiple NFTs
     * @param to Recipient address
     * @param uris Array of metadata URIs
     */
    function batchMint(address to, string[] memory uris) public onlyOwner {
        for (uint256 i = 0; i < uris.length; i++) {
            mint(to, uris[i]);
        }
    }
    
    /**
     * Get total number of NFTs minted
     */
    function getTotalMinted() public view returns (uint256) {
        return _tokenIdCounter.current();
    }
    
    /**
     * Burn an NFT
     * @param tokenId Token ID to burn
     */
    function burn(uint256 tokenId) public override {
        super.burn(tokenId);
    }
    
    // Required overrides for ERC721 and ERC721URIStorage
    
    function tokenURI(uint256 tokenId)
        public
        view
        override(ERC721, ERC721URIStorage)
        returns (string memory)
    {
        return super.tokenURI(tokenId);
    }
    
    function supportsInterface(bytes4 interfaceId)
        public
        view
        override(ERC721, ERC721URIStorage)
        returns (bool)
    {
        return super.supportsInterface(interfaceId);
    }
}
