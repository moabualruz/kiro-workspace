import 'package:flutter/foundation.dart';
import 'package:logger/logger.dart';
import 'package:walletconnect_flutter_v2/walletconnect_flutter_v2.dart';
import 'package:web3dart/web3dart.dart';

/// Supported wallet types for connection
enum WalletType {
  metaMask,
  trustWallet,
  coinbaseWallet,
  walletConnect,
}

/// Wallet connection information
class WalletConnection {
  final String address;
  final String chainId;
  final WalletType walletType;
  final DateTime connectedAt;
  final String? sessionId;

  WalletConnection({
    required this.address,
    required this.chainId,
    required this.walletType,
    required this.connectedAt,
    this.sessionId,
  });

  bool get isConnected => address.isNotEmpty;
}

/// Service for managing wallet connections and interactions
class WalletService extends ChangeNotifier {
  final Logger _logger = Logger();
  
  late Web3Client _web3Client;
  WalletConnection? _currentConnection;
  late Web3App _walletConnect;
  
  // Configuration
  final String projectId;
  final String rpcUrl;
  final int chainId;
  
  WalletService({
    required this.projectId,
    required this.rpcUrl,
    required this.chainId,
  }) {
    _initializeWeb3();
  }

  void _initializeWeb3() {
    _web3Client = Web3Client(rpcUrl, Client());
    _logger.i('Web3Client initialized with RPC: $rpcUrl');
  }

  /// Initialize WalletConnect v2
  Future<void> initializeWalletConnect() async {
    try {
      _walletConnect = Web3App(
        projectId: projectId,
        metadata: const PairingMetadata(
          name: 'Flutter Web3 DApp',
          description: 'Flutter application with Web3 capabilities',
          url: 'https://example.com',
          icons: ['https://example.com/icon.png'],
        ),
      );
      
      // Listen to session events
      _walletConnect.onSessionConnect.subscribe(_onSessionConnect);
      _walletConnect.onSessionDelete.subscribe(_onSessionDelete);
      _walletConnect.onSessionExpire.subscribe(_onSessionExpire);
      
      _logger.i('WalletConnect initialized');
    } catch (e) {
      _logger.e('Failed to initialize WalletConnect: $e');
      rethrow;
    }
  }

  /// Connect to a wallet using WalletConnect
  Future<WalletConnection?> connectWallet({
    required WalletType walletType,
    String? deepLinkUri,
  }) async {
    try {
      _logger.i('Connecting to wallet: $walletType');
      
      // Create connection proposal
      final requiredNamespaces = <String, RequiredNamespace>{
        'eip155': RequiredNamespace(
          chains: ['eip155:$chainId'],
          methods: [
            'eth_sendTransaction',
            'eth_signTransaction',
            'eth_sign',
            'personal_sign',
            'eth_signTypedData',
          ],
          events: ['chainChanged', 'accountsChanged'],
        ),
      };

      final ConnectResponse(:uri, :session) = await _walletConnect.connect(
        requiredNamespaces: requiredNamespaces,
      );

      if (deepLinkUri != null && uri != null) {
        // Handle deep linking for mobile wallets
        _handleDeepLink(walletType, uri, deepLinkUri);
      }

      // Wait for session approval
      if (session != null) {
        return _createWalletConnection(session, walletType);
      }

      return null;
    } catch (e) {
      _logger.e('Failed to connect wallet: $e');
      rethrow;
    }
  }

  /// Handle deep linking for mobile wallet connections
  void _handleDeepLink(WalletType walletType, Uri wcUri, String deepLinkBase) {
    try {
      final encodedUri = Uri.encodeComponent(wcUri.toString());
      
      final deepLinkMap = {
        WalletType.metaMask: 'metamask://wc?uri=$encodedUri',
        WalletType.trustWallet: 'trust://wc?uri=$encodedUri',
        WalletType.coinbaseWallet: 'cbwallet://wc?uri=$encodedUri',
        WalletType.walletConnect: wcUri.toString(),
      };

      final deepLink = deepLinkMap[walletType];
      if (deepLink != null) {
        _logger.i('Deep link for $walletType: $deepLink');
        // In a real app, use url_launcher to open the deep link
        // launchUrl(Uri.parse(deepLink));
      }
    } catch (e) {
      _logger.e('Failed to handle deep link: $e');
    }
  }

  /// Create wallet connection from session
  WalletConnection _createWalletConnection(
    SessionData session,
    WalletType walletType,
  ) {
    // Extract address from session accounts
    final accounts = session.namespaces['eip155']?.accounts ?? [];
    final address = accounts.isNotEmpty
        ? accounts.first.split(':').last
        : '';

    final connection = WalletConnection(
      address: address,
      chainId: chainId.toString(),
      walletType: walletType,
      connectedAt: DateTime.now(),
      sessionId: session.topic,
    );

    _currentConnection = connection;
    notifyListeners();
    _logger.i('Wallet connected: $address');
    
    return connection;
  }

  /// Disconnect from wallet
  Future<void> disconnectWallet() async {
    try {
      if (_currentConnection?.sessionId != null) {
        await _walletConnect.disconnect(
          topic: _currentConnection!.sessionId!,
          reason: const DisconnectReason(
            code: 0,
            message: 'User disconnected',
          ),
        );
      }
      _currentConnection = null;
      notifyListeners();
      _logger.i('Wallet disconnected');
    } catch (e) {
      _logger.e('Failed to disconnect wallet: $e');
      rethrow;
    }
  }

  /// Get wallet balance in Wei
  Future<BigInt> getWalletBalance(String address) async {
    try {
      final balance = await _web3Client.getBalance(
        EthereumAddress.fromHex(address),
      );
      _logger.i('Balance for $address: ${balance.getInWei}');
      return balance.getInWei;
    } catch (e) {
      _logger.e('Failed to get wallet balance: $e');
      rethrow;
    }
  }

  /// Get wallet balance in Ether
  Future<double> getWalletBalanceInEther(String address) async {
    try {
      final balanceWei = await getWalletBalance(address);
      final balanceEther = double.parse(
        EtherAmount.inWei(balanceWei).getValueInUnit(EtherUnit.ether).toString(),
      );
      return balanceEther;
    } catch (e) {
      _logger.e('Failed to get wallet balance in ether: $e');
      rethrow;
    }
  }

  /// Sign a message with the connected wallet
  Future<String> signMessage(String message) async {
    try {
      if (_currentConnection == null) {
        throw Exception('No wallet connected');
      }

      final signature = await _walletConnect.request(
        topic: _currentConnection!.sessionId!,
        chainId: 'eip155:$chainId',
        request: SessionRequestParams(
          method: 'personal_sign',
          params: [
            message,
            _currentConnection!.address,
          ],
        ),
      );

      _logger.i('Message signed successfully');
      return signature.toString();
    } catch (e) {
      _logger.e('Failed to sign message: $e');
      rethrow;
    }
  }

  /// Send a transaction
  Future<String> sendTransaction({
    required String to,
    required BigInt value,
    required String data,
    BigInt? gasLimit,
    BigInt? gasPrice,
  }) async {
    try {
      if (_currentConnection == null) {
        throw Exception('No wallet connected');
      }

      final transaction = {
        'from': _currentConnection!.address,
        'to': to,
        'value': '0x${value.toRadixString(16)}',
        'data': data,
        if (gasLimit != null) 'gas': '0x${gasLimit.toRadixString(16)}',
        if (gasPrice != null) 'gasPrice': '0x${gasPrice.toRadixString(16)}',
      };

      final txHash = await _walletConnect.request(
        topic: _currentConnection!.sessionId!,
        chainId: 'eip155:$chainId',
        request: SessionRequestParams(
          method: 'eth_sendTransaction',
          params: [transaction],
        ),
      );

      _logger.i('Transaction sent: $txHash');
      return txHash.toString();
    } catch (e) {
      _logger.e('Failed to send transaction: $e');
      rethrow;
    }
  }

  /// Get transaction receipt
  Future<TransactionReceipt?> getTransactionReceipt(String txHash) async {
    try {
      final receipt = await _web3Client.getTransactionReceipt(txHash);
      _logger.i('Transaction receipt: ${receipt?.transactionHash}');
      return receipt;
    } catch (e) {
      _logger.e('Failed to get transaction receipt: $e');
      rethrow;
    }
  }

  /// Get current connection
  WalletConnection? get currentConnection => _currentConnection;

  /// Check if wallet is connected
  bool get isConnected => _currentConnection?.isConnected ?? false;

  /// Session connect callback
  void _onSessionConnect(SessionConnect? event) {
    _logger.i('Session connected: ${event?.session.topic}');
    if (event?.session != null) {
      _createWalletConnection(event!.session, WalletType.walletConnect);
    }
  }

  /// Session delete callback
  void _onSessionDelete(SessionDelete? event) {
    _logger.i('Session deleted: ${event?.topic}');
    _currentConnection = null;
    notifyListeners();
  }

  /// Session expire callback
  void _onSessionExpire(SessionExpire? event) {
    _logger.i('Session expired: ${event?.topic}');
    _currentConnection = null;
    notifyListeners();
  }

  @override
  void dispose() {
    _walletConnect.onSessionConnect.unsubscribe();
    _walletConnect.onSessionDelete.unsubscribe();
    _walletConnect.onSessionExpire.unsubscribe();
    super.dispose();
  }
}
