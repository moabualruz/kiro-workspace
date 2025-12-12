import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'package:web3/src/providers/web3_auth_provider.dart';
import 'package:web3/src/services/wallet_service.dart';

/// Widget for connecting to a wallet
class WalletConnectButton extends ConsumerWidget {
  final VoidCallback? onConnected;
  final VoidCallback? onError;
  final bool showLabel;
  final double size;

  const WalletConnectButton({
    Key? key,
    this.onConnected,
    this.onError,
    this.showLabel = true,
    this.size = 48,
  }) : super(key: key);

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final authState = ref.watch(web3AuthProvider);
    final authNotifier = ref.read(web3AuthProvider.notifier);

    if (authState.isAuthenticated) {
      return _buildDisconnectButton(context, ref, authNotifier);
    }

    return _buildConnectButton(context, ref, authNotifier);
  }

  Widget _buildConnectButton(
    BuildContext context,
    WidgetRef ref,
    Web3AuthNotifier authNotifier,
  ) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        ElevatedButton.icon(
          onPressed: () => _showWalletSelection(context, ref, authNotifier),
          icon: const Icon(Icons.account_balance_wallet),
          label: showLabel ? const Text('Connect Wallet') : const SizedBox.shrink(),
        ),
        if (authState.error != null)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Text(
              authState.error!,
              style: const TextStyle(color: Colors.red, fontSize: 12),
            ),
          ),
      ],
    );
  }

  Widget _buildDisconnectButton(
    BuildContext context,
    WidgetRef ref,
    Web3AuthNotifier authNotifier,
  ) {
    final authState = ref.watch(web3AuthProvider);
    final address = authState.address ?? 'Unknown';
    final shortAddress = '${address.substring(0, 6)}...${address.substring(address.length - 4)}';

    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        ElevatedButton.icon(
          onPressed: () => _showDisconnectDialog(context, authNotifier),
          icon: const Icon(Icons.check_circle),
          label: showLabel ? Text(shortAddress) : const SizedBox.shrink(),
          style: ElevatedButton.styleFrom(
            backgroundColor: Colors.green,
          ),
        ),
      ],
    );
  }

  void _showWalletSelection(
    BuildContext context,
    WidgetRef ref,
    Web3AuthNotifier authNotifier,
  ) {
    showModalBottomSheet(
      context: context,
      builder: (context) => _WalletSelectionSheet(
        onWalletSelected: (walletType) async {
          Navigator.pop(context);
          await _connectWallet(context, ref, authNotifier, walletType);
        },
      ),
    );
  }

  Future<void> _connectWallet(
    BuildContext context,
    WidgetRef ref,
    Web3AuthNotifier authNotifier,
    WalletType walletType,
  ) async {
    try {
      final message = 'Sign this message to authenticate: ${DateTime.now().millisecondsSinceEpoch}';
      
      final success = await authNotifier.connectAndAuthenticate(
        walletType: walletType,
        message: message,
      );

      if (success) {
        onConnected?.call();
        if (context.mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            const SnackBar(content: Text('Wallet connected successfully')),
          );
        }
      } else {
        onError?.call();
        if (context.mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(content: Text('Connection failed: ${ref.read(web3AuthProvider).error}')),
          );
        }
      }
    } catch (e) {
      onError?.call();
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Error: $e')),
        );
      }
    }
  }

  void _showDisconnectDialog(
    BuildContext context,
    Web3AuthNotifier authNotifier,
  ) {
    showDialog(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Disconnect Wallet'),
        content: const Text('Are you sure you want to disconnect your wallet?'),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('Cancel'),
          ),
          TextButton(
            onPressed: () {
              authNotifier.logout();
              Navigator.pop(context);
            },
            child: const Text('Disconnect'),
          ),
        ],
      ),
    );
  }
}

/// Wallet selection sheet
class _WalletSelectionSheet extends StatelessWidget {
  final Function(WalletType) onWalletSelected;

  const _WalletSelectionSheet({
    required this.onWalletSelected,
  });

  @override
  Widget build(BuildContext context) {
    return SafeArea(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Padding(
            padding: const EdgeInsets.all(16),
            child: Text(
              'Select a Wallet',
              style: Theme.of(context).textTheme.titleLarge,
            ),
          ),
          _WalletOption(
            name: 'MetaMask',
            icon: Icons.account_balance_wallet,
            onTap: () => onWalletSelected(WalletType.metaMask),
          ),
          _WalletOption(
            name: 'Trust Wallet',
            icon: Icons.security,
            onTap: () => onWalletSelected(WalletType.trustWallet),
          ),
          _WalletOption(
            name: 'Coinbase Wallet',
            icon: Icons.account_balance,
            onTap: () => onWalletSelected(WalletType.coinbaseWallet),
          ),
          _WalletOption(
            name: 'WalletConnect',
            icon: Icons.qr_code_2,
            onTap: () => onWalletSelected(WalletType.walletConnect),
          ),
          const SizedBox(height: 16),
        ],
      ),
    );
  }
}

/// Individual wallet option
class _WalletOption extends StatelessWidget {
  final String name;
  final IconData icon;
  final VoidCallback onTap;

  const _WalletOption({
    required this.name,
    required this.icon,
    required this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    return ListTile(
      leading: Icon(icon),
      title: Text(name),
      onTap: onTap,
    );
  }
}

/// QR code display for wallet connection
class WalletConnectQRCode extends StatelessWidget {
  final String wcUri;
  final double size;

  const WalletConnectQRCode({
    Key? key,
    required this.wcUri,
    this.size = 300,
  }) : super(key: key);

  @override
  Widget build(BuildContext context) {
    return Center(
      child: QrImage(
        data: wcUri,
        version: QrVersions.auto,
        size: size,
        backgroundColor: Colors.white,
        errorCorrectionLevel: QrErrorCorrectLevel.H,
      ),
    );
  }
}
