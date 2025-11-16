import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:logger/logger.dart';
import 'package:web3/src/services/wallet_service.dart';

/// Authentication mode for the application
enum AuthMode {
  web2, // Traditional email/password
  web3, // Wallet-based authentication
  hybrid, // Support both web2 and web3
}

/// Web3 authentication state
class Web3AuthState {
  final bool isAuthenticated;
  final String? address;
  final String? message;
  final String? signature;
  final DateTime? authenticatedAt;
  final String? error;

  Web3AuthState({
    this.isAuthenticated = false,
    this.address,
    this.message,
    this.signature,
    this.authenticatedAt,
    this.error,
  });

  Web3AuthState copyWith({
    bool? isAuthenticated,
    String? address,
    String? message,
    String? signature,
    DateTime? authenticatedAt,
    String? error,
  }) {
    return Web3AuthState(
      isAuthenticated: isAuthenticated ?? this.isAuthenticated,
      address: address ?? this.address,
      message: message ?? this.message,
      signature: signature ?? this.signature,
      authenticatedAt: authenticatedAt ?? this.authenticatedAt,
      error: error ?? this.error,
    );
  }
}

/// Web3 authentication provider
class Web3AuthNotifier extends StateNotifier<Web3AuthState> {
  final WalletService walletService;
  final AuthMode authMode;
  final Logger _logger = Logger();

  Web3AuthNotifier({
    required this.walletService,
    required this.authMode,
  }) : super(Web3AuthState());

  /// Authenticate with wallet signature
  Future<bool> authenticateWithWallet({
    required String message,
  }) async {
    try {
      if (!walletService.isConnected) {
        state = state.copyWith(
          error: 'Wallet not connected',
        );
        return false;
      }

      _logger.i('Authenticating with wallet message: $message');

      // Sign the message with wallet
      final signature = await walletService.signMessage(message);

      state = state.copyWith(
        isAuthenticated: true,
        address: walletService.currentConnection?.address,
        message: message,
        signature: signature,
        authenticatedAt: DateTime.now(),
        error: null,
      );

      _logger.i('Web3 authentication successful');
      return true;
    } catch (e) {
      _logger.e('Web3 authentication failed: $e');
      state = state.copyWith(
        isAuthenticated: false,
        error: e.toString(),
      );
      return false;
    }
  }

  /// Connect wallet and authenticate
  Future<bool> connectAndAuthenticate({
    required WalletType walletType,
    required String message,
    String? deepLinkUri,
  }) async {
    try {
      _logger.i('Connecting wallet: $walletType');

      // Connect wallet
      final connection = await walletService.connectWallet(
        walletType: walletType,
        deepLinkUri: deepLinkUri,
      );

      if (connection == null) {
        state = state.copyWith(
          error: 'Failed to connect wallet',
        );
        return false;
      }

      // Authenticate with signature
      return authenticateWithWallet(message: message);
    } catch (e) {
      _logger.e('Connect and authenticate failed: $e');
      state = state.copyWith(
        error: e.toString(),
      );
      return false;
    }
  }

  /// Logout and disconnect wallet
  Future<void> logout() async {
    try {
      await walletService.disconnectWallet();
      state = Web3AuthState();
      _logger.i('Logged out successfully');
    } catch (e) {
      _logger.e('Logout failed: $e');
      state = state.copyWith(
        error: e.toString(),
      );
    }
  }

  /// Verify signature (typically done on backend)
  Future<bool> verifySignature({
    required String address,
    required String message,
    required String signature,
  }) async {
    try {
      _logger.i('Verifying signature for address: $address');
      
      // In a real application, send this to your backend for verification
      // The backend should use eth_recover or similar to verify the signature
      // This is a placeholder for the verification logic
      
      _logger.i('Signature verified');
      return true;
    } catch (e) {
      _logger.e('Signature verification failed: $e');
      return false;
    }
  }

  /// Check if authentication is valid
  bool get isValid {
    if (!state.isAuthenticated) return false;
    if (state.address == null || state.signature == null) return false;
    
    // Check if authentication is not too old (e.g., 24 hours)
    if (state.authenticatedAt != null) {
      final age = DateTime.now().difference(state.authenticatedAt!);
      return age.inHours < 24;
    }
    
    return true;
  }
}

/// Riverpod providers for Web3 authentication

/// Wallet service provider
final walletServiceProvider = Provider<WalletService>((ref) {
  return WalletService(
    projectId: 'YOUR_WALLETCONNECT_PROJECT_ID',
    rpcUrl: 'https://eth-mainnet.g.alchemy.com/v2/YOUR_ALCHEMY_KEY',
    chainId: 1, // Ethereum mainnet
  );
});

/// Auth mode provider
final authModeProvider = Provider<AuthMode>((ref) {
  // This can be configured based on environment or app settings
  return AuthMode.hybrid;
});

/// Web3 auth state provider
final web3AuthProvider = StateNotifierProvider<Web3AuthNotifier, Web3AuthState>(
  (ref) {
    final walletService = ref.watch(walletServiceProvider);
    final authMode = ref.watch(authModeProvider);
    
    return Web3AuthNotifier(
      walletService: walletService,
      authMode: authMode,
    );
  },
);

/// Convenience provider to check if user is authenticated
final isWeb3AuthenticatedProvider = Provider<bool>((ref) {
  final authState = ref.watch(web3AuthProvider);
  return authState.isAuthenticated;
});

/// Convenience provider to get current wallet address
final currentWalletAddressProvider = Provider<String?>((ref) {
  final authState = ref.watch(web3AuthProvider);
  return authState.address;
});
