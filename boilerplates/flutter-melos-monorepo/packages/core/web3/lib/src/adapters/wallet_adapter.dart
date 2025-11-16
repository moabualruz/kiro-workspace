import 'package:web3/src/services/wallet_service.dart';

/// Abstract base class for wallet adapters
/// Allows for extensible wallet support beyond WalletConnect
abstract class WalletAdapter {
  /// Wallet type identifier
  String get walletId;

  /// Display name for the wallet
  String get displayName;

  /// Icon URL for the wallet
  String get iconUrl;

  /// Check if wallet is installed on device
  Future<bool> isInstalled();

  /// Connect to the wallet
  Future<WalletConnection?> connect({
    required String projectId,
    required String rpcUrl,
    required int chainId,
  });

  /// Disconnect from the wallet
  Future<void> disconnect();

  /// Sign a message
  Future<String> signMessage(String message);

  /// Send a transaction
  Future<String> sendTransaction({
    required String to,
    required BigInt value,
    required String data,
  });

  /// Get wallet address
  Future<String?> getAddress();

  /// Get wallet balance
  Future<BigInt> getBalance();
}

/// MetaMask wallet adapter
class MetaMaskAdapter extends WalletAdapter {
  @override
  String get walletId => 'metamask';

  @override
  String get displayName => 'MetaMask';

  @override
  String get iconUrl => 'https://upload.wikimedia.org/wikipedia/commons/3/36/MetaMask_Fox.svg';

  @override
  Future<bool> isInstalled() async {
    // Check if MetaMask is installed on device
    // Implementation depends on platform-specific code
    return true;
  }

  @override
  Future<WalletConnection?> connect({
    required String projectId,
    required String rpcUrl,
    required int chainId,
  }) async {
    // MetaMask connection logic
    throw UnimplementedError();
  }

  @override
  Future<void> disconnect() async {
    // MetaMask disconnection logic
    throw UnimplementedError();
  }

  @override
  Future<String> signMessage(String message) async {
    throw UnimplementedError();
  }

  @override
  Future<String> sendTransaction({
    required String to,
    required BigInt value,
    required String data,
  }) async {
    throw UnimplementedError();
  }

  @override
  Future<String?> getAddress() async {
    throw UnimplementedError();
  }

  @override
  Future<BigInt> getBalance() async {
    throw UnimplementedError();
  }
}

/// Trust Wallet adapter
class TrustWalletAdapter extends WalletAdapter {
  @override
  String get walletId => 'trustwallet';

  @override
  String get displayName => 'Trust Wallet';

  @override
  String get iconUrl => 'https://trustwallet.com/assets/images/trust-wallet-logo.png';

  @override
  Future<bool> isInstalled() async {
    return true;
  }

  @override
  Future<WalletConnection?> connect({
    required String projectId,
    required String rpcUrl,
    required int chainId,
  }) async {
    throw UnimplementedError();
  }

  @override
  Future<void> disconnect() async {
    throw UnimplementedError();
  }

  @override
  Future<String> signMessage(String message) async {
    throw UnimplementedError();
  }

  @override
  Future<String> sendTransaction({
    required String to,
    required BigInt value,
    required String data,
  }) async {
    throw UnimplementedError();
  }

  @override
  Future<String?> getAddress() async {
    throw UnimplementedError();
  }

  @override
  Future<BigInt> getBalance() async {
    throw UnimplementedError();
  }
}

/// Coinbase Wallet adapter
class CoinbaseWalletAdapter extends WalletAdapter {
  @override
  String get walletId => 'coinbasewallet';

  @override
  String get displayName => 'Coinbase Wallet';

  @override
  String get iconUrl => 'https://avatars.githubusercontent.com/u/18732972';

  @override
  Future<bool> isInstalled() async {
    return true;
  }

  @override
  Future<WalletConnection?> connect({
    required String projectId,
    required String rpcUrl,
    required int chainId,
  }) async {
    throw UnimplementedError();
  }

  @override
  Future<void> disconnect() async {
    throw UnimplementedError();
  }

  @override
  Future<String> signMessage(String message) async {
    throw UnimplementedError();
  }

  @override
  Future<String> sendTransaction({
    required String to,
    required BigInt value,
    required String data,
  }) async {
    throw UnimplementedError();
  }

  @override
  Future<String?> getAddress() async {
    throw UnimplementedError();
  }

  @override
  Future<BigInt> getBalance() async {
    throw UnimplementedError();
  }
}

/// Wallet adapter registry for managing multiple adapters
class WalletAdapterRegistry {
  final Map<String, WalletAdapter> _adapters = {};

  /// Register a wallet adapter
  void register(WalletAdapter adapter) {
    _adapters[adapter.walletId] = adapter;
  }

  /// Get adapter by wallet ID
  WalletAdapter? getAdapter(String walletId) {
    return _adapters[walletId];
  }

  /// Get all available adapters
  List<WalletAdapter> getAvailableAdapters() {
    return _adapters.values.toList();
  }

  /// Get installed adapters
  Future<List<WalletAdapter>> getInstalledAdapters() async {
    final installed = <WalletAdapter>[];
    for (final adapter in _adapters.values) {
      if (await adapter.isInstalled()) {
        installed.add(adapter);
      }
    }
    return installed;
  }
}
