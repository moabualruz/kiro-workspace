import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:web3/src/providers/web3_auth_provider.dart';
import 'package:web3/src/services/wallet_service.dart';

/// Provider for wallet balance
final walletBalanceProvider = FutureProvider.family<double, String>((ref, address) async {
  final walletService = ref.watch(walletServiceProvider);
  return walletService.getWalletBalanceInEther(address);
});

/// Widget to display wallet balance
class WalletBalanceWidget extends ConsumerWidget {
  final String? address;
  final bool showRefresh;

  const WalletBalanceWidget({
    Key? key,
    this.address,
    this.showRefresh = true,
  }) : super(key: key);

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final authState = ref.watch(web3AuthProvider);
    final walletAddress = address ?? authState.address;

    if (walletAddress == null) {
      return const Center(
        child: Text('No wallet connected'),
      );
    }

    final balanceAsync = ref.watch(walletBalanceProvider(walletAddress));

    return balanceAsync.when(
      data: (balance) => _buildBalanceCard(context, ref, walletAddress, balance),
      loading: () => const Center(child: CircularProgressIndicator()),
      error: (error, stack) => Center(
        child: Text('Error loading balance: $error'),
      ),
    );
  }

  Widget _buildBalanceCard(
    BuildContext context,
    WidgetRef ref,
    String address,
    double balance,
  ) {
    final shortAddress = '${address.substring(0, 6)}...${address.substring(address.length - 4)}';

    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Text(
                      'Wallet Balance',
                      style: TextStyle(fontSize: 12, color: Colors.grey),
                    ),
                    const SizedBox(height: 4),
                    Text(
                      '${balance.toStringAsFixed(4)} ETH',
                      style: Theme.of(context).textTheme.headlineSmall,
                    ),
                    const SizedBox(height: 8),
                    Text(
                      shortAddress,
                      style: const TextStyle(fontSize: 12, color: Colors.grey),
                    ),
                  ],
                ),
                if (showRefresh)
                  IconButton(
                    icon: const Icon(Icons.refresh),
                    onPressed: () {
                      ref.refresh(walletBalanceProvider(address));
                    },
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// NFT item model
class NFTItem {
  final String id;
  final String name;
  final String? imageUrl;
  final String contractAddress;
  final String tokenId;
  final String? description;

  NFTItem({
    required this.id,
    required this.name,
    this.imageUrl,
    required this.contractAddress,
    required this.tokenId,
    this.description,
  });
}

/// Provider for fetching NFTs (placeholder - integrate with NFT API)
final nftListProvider = FutureProvider.family<List<NFTItem>, String>((ref, address) async {
  // This is a placeholder. In a real app, you would:
  // 1. Call an NFT API like Moralis, Alchemy, or OpenSea
  // 2. Parse the response and return NFT list
  // 3. Cache the results
  
  // Example implementation:
  // final response = await http.get(
  //   Uri.parse('https://api.moralis.io/api/v2/$address/nft'),
  //   headers: {'X-API-Key': 'YOUR_MORALIS_KEY'},
  // );
  // if (response.statusCode == 200) {
  //   final data = jsonDecode(response.body);
  //   return (data['result'] as List)
  //       .map((nft) => NFTItem.fromJson(nft))
  //       .toList();
  // }
  
  return [];
});

/// Widget to display NFT gallery
class NFTGalleryWidget extends ConsumerWidget {
  final String? address;
  final int crossAxisCount;

  const NFTGalleryWidget({
    Key? key,
    this.address,
    this.crossAxisCount = 2,
  }) : super(key: key);

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final authState = ref.watch(web3AuthProvider);
    final walletAddress = address ?? authState.address;

    if (walletAddress == null) {
      return const Center(
        child: Text('No wallet connected'),
      );
    }

    final nftsAsync = ref.watch(nftListProvider(walletAddress));

    return nftsAsync.when(
      data: (nfts) {
        if (nfts.isEmpty) {
          return const Center(
            child: Text('No NFTs found'),
          );
        }

        return GridView.builder(
          gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
            crossAxisCount: crossAxisCount,
            crossAxisSpacing: 8,
            mainAxisSpacing: 8,
          ),
          itemCount: nfts.length,
          itemBuilder: (context, index) => _NFTCard(nft: nfts[index]),
        );
      },
      loading: () => const Center(child: CircularProgressIndicator()),
      error: (error, stack) => Center(
        child: Text('Error loading NFTs: $error'),
      ),
    );
  }
}

/// Individual NFT card
class _NFTCard extends StatelessWidget {
  final NFTItem nft;

  const _NFTCard({required this.nft});

  @override
  Widget build(BuildContext context) {
    return Card(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Expanded(
            child: Container(
              color: Colors.grey[300],
              child: nft.imageUrl != null
                  ? Image.network(
                      nft.imageUrl!,
                      fit: BoxFit.cover,
                      errorBuilder: (context, error, stackTrace) {
                        return const Center(
                          child: Icon(Icons.image_not_supported),
                        );
                      },
                    )
                  : const Center(
                      child: Icon(Icons.image),
                    ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.all(8),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  nft.name,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(fontWeight: FontWeight.bold),
                ),
                if (nft.description != null)
                  Text(
                    nft.description!,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(fontSize: 12, color: Colors.grey),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// Widget to display wallet assets summary
class WalletAssetsWidget extends ConsumerWidget {
  final String? address;

  const WalletAssetsWidget({
    Key? key,
    this.address,
  }) : super(key: key);

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final authState = ref.watch(web3AuthProvider);
    final walletAddress = address ?? authState.address;

    if (walletAddress == null) {
      return const Center(
        child: Text('No wallet connected'),
      );
    }

    final balanceAsync = ref.watch(walletBalanceProvider(walletAddress));
    final nftsAsync = ref.watch(nftListProvider(walletAddress));

    return SingleChildScrollView(
      child: Column(
        children: [
          balanceAsync.when(
            data: (balance) => _buildBalanceSection(context, walletAddress, balance),
            loading: () => const Padding(
              padding: EdgeInsets.all(16),
              child: CircularProgressIndicator(),
            ),
            error: (error, stack) => Padding(
              padding: const EdgeInsets.all(16),
              child: Text('Error loading balance: $error'),
            ),
          ),
          const Divider(),
          Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'NFTs',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
                const SizedBox(height: 16),
                nftsAsync.when(
                  data: (nfts) => Text('${nfts.length} NFTs'),
                  loading: () => const CircularProgressIndicator(),
                  error: (error, stack) => Text('Error: $error'),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildBalanceSection(
    BuildContext context,
    String address,
    double balance,
  ) {
    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'Balance',
            style: Theme.of(context).textTheme.titleMedium,
          ),
          const SizedBox(height: 8),
          Text(
            '${balance.toStringAsFixed(4)} ETH',
            style: Theme.of(context).textTheme.headlineSmall,
          ),
        ],
      ),
    );
  }
}
