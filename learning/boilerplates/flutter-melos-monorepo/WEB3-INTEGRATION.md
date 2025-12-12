# Web3 Integration Guide for Flutter Melos Monorepo

This guide documents wallet integration patterns and Web3 capabilities for the Flutter Melos monorepo boilerplate.

## Overview

The Web3 integration provides:

- **Wallet Connection**: Connect to MetaMask, Trust Wallet, Coinbase Wallet, and other WalletConnect-compatible wallets
- **Transaction Signing**: Sign messages and transactions for authentication and blockchain interactions
- **Balance Management**: Fetch and display wallet balances
- **NFT Display**: Show NFTs from connected wallets
- **Hybrid Authentication**: Support both traditional (email/password) and Web3 (wallet) authentication
- **Multi-Chain Support**: Support for Ethereum, Polygon, Arbitrum, and other EVM-compatible chains

## Architecture

### Package Structure

```
packages/core/web3/
├── lib/
│   ├── src/
│   │   ├── services/
│   │   │   └── wallet_service.dart          # Core wallet service
│   │   ├── adapters/
│   │   │   └── wallet_adapter.dart          # Wallet adapter pattern
│   │   ├── providers/
│   │   │   └── web3_auth_provider.dart      # Riverpod providers
│   │   └── widgets/
│   │       ├── wallet_connect_button.dart   # Connection UI
│   │       └── wallet_balance_widget.dart   # Balance & NFT display
│   └── web3.dart                            # Main export
├── pubspec.yaml
└── README.md
```

### Key Components

#### 1. WalletService

Core service for blockchain interactions:

```dart
class WalletService extends ChangeNotifier {
  // Initialize Web3 client
  void _initializeWeb3()
  
  // Initialize WalletConnect
  Future<void> initializeWalletConnect()
  
  // Connect to wallet
  Future<WalletConnection?> connectWallet({
    required WalletType walletType,
    String? deepLinkUri,
  })
  
  // Get wallet balance
  Future<BigInt> getWalletBalance(String address)
  Future<double> getWalletBalanceInEther(String address)
  
  // Sign message
  Future<String> signMessage(String message)
  
  // Send transaction
  Future<String> sendTransaction({...})
  
  // Get transaction receipt
  Future<TransactionReceipt?> getTransactionReceipt(String txHash)
}
```

#### 2. Wallet Adapter Pattern

Extensible adapter pattern for wallet support:

```dart
abstract class WalletAdapter {
  String get walletId;
  String get displayName;
  String get iconUrl;
  
  Future<bool> isInstalled();
  Future<WalletConnection?> connect({...});
  Future<void> disconnect();
  Future<String> signMessage(String message);
  Future<String> sendTransaction({...});
  Future<String?> getAddress();
  Future<BigInt> getBalance();
}
```

Built-in adapters:

- `MetaMaskAdapter`
- `TrustWalletAdapter`
- `CoinbaseWalletAdapter`

#### 3. Web3 Authentication Provider

Riverpod-based authentication state management:

```dart
class Web3AuthNotifier extends StateNotifier<Web3AuthState> {
  // Authenticate with wallet signature
  Future<bool> authenticateWithWallet({required String message})
  
  // Connect wallet and authenticate
  Future<bool> connectAndAuthenticate({
    required WalletType walletType,
    required String message,
    String? deepLinkUri,
  })
  
  // Logout and disconnect
  Future<void> logout()
  
  // Verify signature
  Future<bool> verifySignature({...})
  
  // Check if authentication is valid
  bool get isValid
}
```

#### 4. UI Components

**WalletConnectButton**: Connect/disconnect button with wallet selection

```dart
WalletConnectButton(
  onConnected: () { print('Connected'); },
  onError: () { print('Error'); },
  showLabel: true,
  size: 48,
)
```

**WalletBalanceWidget**: Display wallet balance

```dart
WalletBalanceWidget(
  address: '0x...', // Optional, uses current connection if null
  showRefresh: true,
)
```

**NFTGalleryWidget**: Display NFTs from wallet

```dart
NFTGalleryWidget(
  address: '0x...', // Optional
  crossAxisCount: 2,
)
```

**WalletAssetsWidget**: Combined balance and NFT display

```dart
WalletAssetsWidget(
  address: '0x...', // Optional
)
```

## Wallet Connection Flows

### Flow 1: MetaMask Mobile (Deep Linking)

```
User taps "Connect Wallet"
    ↓
Selects "MetaMask"
    ↓
Deep link opens MetaMask app
    ↓
User approves connection
    ↓
MetaMask returns to app with session
    ↓
WalletConnection established
```

### Flow 2: WalletConnect (QR Code)

```
User taps "Connect Wallet"
    ↓
Selects "WalletConnect"
    ↓
QR code displayed
    ↓
User scans with wallet app
    ↓
User approves connection
    ↓
Session established via WalletConnect bridge
```

### Flow 3: Hybrid Authentication

```
User on login screen
    ↓
Choose: Email/Password OR Wallet
    ↓
If Email/Password:
  - Traditional authentication flow
  
If Wallet:
  - Connect wallet
  - Sign authentication message
  - Verify signature on backend
  - Issue JWT token
```

## Implementation Examples

### Example 1: Basic Wallet Connection

```dart
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:web3/web3.dart';

class ConnectWalletPage extends ConsumerWidget {
  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return Scaffold(
      appBar: AppBar(title: const Text('Connect Wallet')),
      body: Center(
        child: WalletConnectButton(
          onConnected: () {
            ScaffoldMessenger.of(context).showSnackBar(
              const SnackBar(content: Text('Wallet connected!')),
            );
          },
          onError: () {
            ScaffoldMessenger.of(context).showSnackBar(
              const SnackBar(content: Text('Connection failed')),
            );
          },
        ),
      ),
    );
  }
}
```

### Example 2: Wallet Authentication

```dart
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:web3/web3.dart';

class LoginPage extends ConsumerWidget {
  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final authState = ref.watch(web3AuthProvider);
    
    return Scaffold(
      appBar: AppBar(title: const Text('Login')),
      body: Center(
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            if (authState.isAuthenticated)
              Column(
                children: [
                  const Text('Authenticated!'),
                  Text('Address: ${authState.address}'),
                  ElevatedButton(
                    onPressed: () {
                      ref.read(web3AuthProvider.notifier).logout();
                    },
                    child: const Text('Logout'),
                  ),
                ],
              )
            else
              ElevatedButton(
                onPressed: () async {
                  final authNotifier = ref.read(web3AuthProvider.notifier);
                  final message = 'Sign to login: ${DateTime.now().millisecondsSinceEpoch}';
                  
                  final success = await authNotifier.connectAndAuthenticate(
                    walletType: WalletType.metaMask,
                    message: message,
                  );
                  
                  if (success && context.mounted) {
                    Navigator.of(context).pushReplacementNamed('/home');
                  }
                },
                child: const Text('Login with Wallet'),
              ),
            if (authState.error != null)
              Padding(
                padding: const EdgeInsets.only(top: 16),
                child: Text(
                  'Error: ${authState.error}',
                  style: const TextStyle(color: Colors.red),
                ),
              ),
          ],
        ),
      ),
    );
  }
}
```

### Example 3: Display Wallet Balance and NFTs

```dart
import 'package:flutter/material.dart';
import 'package:web3/web3.dart';

class WalletPage extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('My Wallet')),
      body: SingleChildScrollView(
        child: Column(
          children: [
            const Padding(
              padding: EdgeInsets.all(16),
              child: WalletBalanceWidget(),
            ),
            const Divider(),
            Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'My NFTs',
                    style: Theme.of(context).textTheme.titleLarge,
                  ),
                  const SizedBox(height: 16),
                  const SizedBox(
                    height: 400,
                    child: NFTGalleryWidget(crossAxisCount: 2),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
```

### Example 4: Send Transaction

```dart
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:web3/web3.dart';

class TransactionService {
  final Ref ref;
  
  TransactionService(this.ref);
  
  Future<String?> sendEther({
    required String toAddress,
    required double amount,
  }) async {
    try {
      final walletService = ref.read(walletServiceProvider);
      
      // Convert Ether to Wei
      final amountInWei = BigInt.from(amount * 1e18);
      
      // Send transaction
      final txHash = await walletService.sendTransaction(
        to: toAddress,
        value: amountInWei,
        data: '0x',
      );
      
      print('Transaction sent: $txHash');
      
      // Wait for confirmation
      final receipt = await walletService.getTransactionReceipt(txHash);
      print('Transaction confirmed in block: ${receipt?.blockNumber}');
      
      return txHash;
    } catch (e) {
      print('Error sending transaction: $e');
      return null;
    }
  }
}
```

## Configuration

### WalletConnect Project ID

1. Go to <https://cloud.walletconnect.com>
2. Create a new project
3. Copy the Project ID
4. Add to your app configuration:

```dart
final walletServiceProvider = Provider<WalletService>((ref) {
  return WalletService(
    projectId: 'YOUR_WALLETCONNECT_PROJECT_ID',
    rpcUrl: 'https://eth-mainnet.g.alchemy.com/v2/YOUR_ALCHEMY_KEY',
    chainId: 1,
  );
});
```

### RPC Provider

Use a reliable RPC provider:

- **Alchemy**: <https://www.alchemy.com/>
- **Infura**: <https://infura.io/>
- **QuickNode**: <https://www.quicknode.com/>
- **Ankr**: <https://www.ankr.com/>

### Supported Networks

| Network | Chain ID | RPC URL |
|---------|----------|---------|
| Ethereum Mainnet | 1 | <https://eth-mainnet.g.alchemy.com/v2/{key}> |
| Sepolia Testnet | 11155111 | <https://eth-sepolia.g.alchemy.com/v2/{key}> |
| Polygon | 137 | <https://polygon-mainnet.g.alchemy.com/v2/{key}> |
| Arbitrum | 42161 | <https://arb-mainnet.g.alchemy.com/v2/{key}> |
| Optimism | 10 | <https://opt-mainnet.g.alchemy.com/v2/{key}> |

## Security Considerations

### 1. Message Signing for Authentication

Always include a timestamp to prevent replay attacks:

```dart
final timestamp = DateTime.now().millisecondsSinceEpoch;
final message = 'Sign this message to authenticate: $timestamp';
final signature = await walletService.signMessage(message);
```

### 2. Backend Signature Verification

Never trust signatures on the client. Always verify on your backend:

```javascript
// Node.js example with ethers.js
const recoveredAddress = ethers.utils.verifyMessage(message, signature);
if (recoveredAddress.toLowerCase() === userAddress.toLowerCase()) {
  // Signature is valid, issue JWT token
}
```

### 3. Secure Storage

Never store private keys in plain text:

```dart
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

const storage = FlutterSecureStorage();

// Store securely
await storage.write(key: 'private_key', value: privateKey);

// Retrieve
final key = await storage.read(key: 'private_key');

// Delete when done
await storage.delete(key: 'private_key');
```

### 4. HTTPS Only

Always use HTTPS for RPC calls and API endpoints:

```dart
// ✅ Good
final rpcUrl = 'https://eth-mainnet.g.alchemy.com/v2/key';

// ❌ Bad
final rpcUrl = 'http://eth-mainnet.g.alchemy.com/v2/key';
```

### 5. Rate Limiting

Implement rate limiting to prevent abuse:

```dart
// Use Riverpod's caching to avoid excessive RPC calls
final balance = ref.watch(walletBalanceProvider(address));

// Manually refresh only when needed
ref.refresh(walletBalanceProvider(address));
```

## Testing

### Unit Tests

```dart
import 'package:flutter_test/flutter_test.dart';
import 'package:web3/web3.dart';

void main() {
  group('WalletService', () {
    late WalletService walletService;
    
    setUp(() {
      walletService = WalletService(
        projectId: 'test_project_id',
        rpcUrl: 'http://localhost:8545',
        chainId: 1,
      );
    });
    
    test('should initialize Web3 client', () {
      expect(walletService, isNotNull);
    });
    
    test('should get wallet balance', () async {
      final balance = await walletService.getWalletBalance(
        '0x742d35Cc6634C0532925a3b844Bc9e7595f42bE',
      );
      expect(balance, isNotNull);
    });
  });
}
```

### Integration Tests

```dart
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  
  testWidgets('Wallet connection flow', (WidgetTester tester) async {
    await tester.pumpWidget(const MyApp());
    
    // Find and tap connect button
    await tester.tap(find.byType(WalletConnectButton));
    await tester.pumpAndSettle();
    
    // Verify wallet selection appears
    expect(find.text('Select a Wallet'), findsOneWidget);
  });
}
```

## Troubleshooting

### Issue: WalletConnect Connection Fails

**Solution:**

1. Verify Project ID is valid
2. Check RPC URL is accessible
3. Ensure wallet app is installed
4. Check internet connection

### Issue: Deep Linking Not Working

**Solution:**

1. Configure deep links in `AndroidManifest.xml` and `Info.plist`
2. Test with: `adb shell am start -W -a android.intent.action.VIEW -d "metamask://wc?uri=..."`
3. Ensure wallet app supports deep linking

### Issue: Balance Not Updating

**Solution:**

1. Manually refresh: `ref.refresh(walletBalanceProvider(address))`
2. Check RPC rate limits
3. Verify address format (should be checksummed)

## Resources

- [WalletConnect Documentation](https://docs.walletconnect.com/)
- [web3dart GitHub](https://github.com/simolus3/web3dart)
- [Ethereum JSON-RPC API](https://ethereum.org/en/developers/docs/apis/json-rpc/)
- [MetaMask Documentation](https://docs.metamask.io/)
- [Trust Wallet Documentation](https://developer.trustwallet.com/)
- [Coinbase Wallet Documentation](https://docs.coinbase.com/wallet-sdk/docs)

## Next Steps

1. **Implement NFT API Integration**: Integrate with Moralis, Alchemy, or OpenSea API for NFT data
2. **Add Token Support**: Support ERC-20 token transfers and balance display
3. **Implement Smart Contract Interaction**: Add templates for common smart contract interactions
4. **Add Gas Estimation**: Implement gas price estimation and optimization
5. **Multi-Chain Support**: Add support for multiple blockchain networks
6. **Wallet Adapter Expansion**: Add more wallet adapters (Ledger, Trezor, etc.)
