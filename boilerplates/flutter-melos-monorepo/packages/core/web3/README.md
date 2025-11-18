# Web3 Package

Flutter Web3 integration package providing wallet connection, transaction signing, and blockchain interaction capabilities.

## Features

- **WalletConnect v2 Integration**: Connect to multiple wallets (MetaMask, Trust Wallet, Coinbase Wallet)
- **Wallet Signature Authentication**: Sign messages for authentication
- **Transaction Signing and Sending**: Send transactions to the blockchain
- **Balance Fetching**: Get wallet balance in Wei and Ether
- **NFT Display**: Display NFTs from connected wallet
- **QR Code Support**: Generate QR codes for wallet connection
- **Deep Linking**: Support for mobile wallet deep linking
- **Hybrid Authentication**: Support both Web2 and Web3 authentication modes
- **Riverpod Integration**: State management with Riverpod

## Installation

Add to your `pubspec.yaml`:

```yaml
dependencies:
  web3:
    path: ../packages/core/web3
```

## Quick Start

### 1. Initialize WalletConnect

```dart
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:web3/web3.dart';

void main() async {
  final container = ProviderContainer();
  
  // Initialize WalletConnect
  final walletService = container.read(walletServiceProvider);
  await walletService.initializeWalletConnect();
  
  runApp(
    UncontrolledProviderScope(
      container: container,
      child: const MyApp(),
    ),
  );
}
```

### 2. Add Wallet Connect Button

```dart
import 'package:flutter/material.dart';
import 'package:web3/web3.dart';

class MyPage extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Web3 App')),
      body: Center(
        child: WalletConnectButton(
          onConnected: () {
            print('Wallet connected!');
          },
          onError: () {
            print('Connection failed');
          },
        ),
      ),
    );
  }
}
```

### 3. Display Wallet Balance

```dart
import 'package:flutter/material.dart';
import 'package:web3/web3.dart';

class BalancePage extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Wallet Balance')),
      body: const WalletBalanceWidget(),
    );
  }
}
```

### 4. Display NFTs

```dart
import 'package:flutter/material.dart';
import 'package:web3/web3.dart';

class NFTPage extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('My NFTs')),
      body: const NFTGalleryWidget(crossAxisCount: 2),
    );
  }
}
```

## Wallet Connection Flow

### MetaMask / Trust Wallet (Mobile)

1. User taps "Connect Wallet"
2. Selects wallet type (MetaMask, Trust Wallet, etc.)
3. Deep link opens wallet app
4. User approves connection
5. Wallet returns to app with session

### WalletConnect (QR Code)

1. User taps "Connect Wallet"
2. Selects "WalletConnect"
3. QR code is displayed
4. User scans with wallet app
5. User approves connection
6. Session established

## Authentication with Wallet Signature

```dart
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:web3/web3.dart';

class LoginPage extends ConsumerWidget {
  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return ElevatedButton(
      onPressed: () async {
        final authNotifier = ref.read(web3AuthProvider.notifier);
        
        // Create a message to sign
        final message = 'Sign this message to authenticate: ${DateTime.now().millisecondsSinceEpoch}';
        
        // Connect wallet and authenticate
        final success = await authNotifier.connectAndAuthenticate(
          walletType: WalletType.metaMask,
          message: message,
        );
        
        if (success) {
          // User authenticated, proceed to app
          Navigator.of(context).pushReplacementNamed('/home');
        }
      },
      child: const Text('Login with Wallet'),
    );
  }
}
```

## Sending Transactions

```dart
import 'package:web3/web3.dart';

final walletService = ref.read(walletServiceProvider);

// Send transaction
final txHash = await walletService.sendTransaction(
  to: '0x742d35Cc6634C0532925a3b844Bc9e7595f42bE',
  value: BigInt.from(1000000000000000000), // 1 ETH in Wei
  data: '0x', // Empty data for simple transfer
);

print('Transaction sent: $txHash');

// Get transaction receipt
final receipt = await walletService.getTransactionReceipt(txHash);
print('Transaction confirmed: ${receipt?.blockNumber}');
```

## Hybrid Authentication (Web2 + Web3)

```dart
import 'package:web3/web3.dart';

// Configure auth mode
final authModeProvider = Provider<AuthMode>((ref) {
  return AuthMode.hybrid; // Support both email/password and wallet
});

// In your login screen, show both options
class LoginPage extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        // Traditional email/password login
        TextField(
          decoration: const InputDecoration(hintText: 'Email'),
        ),
        TextField(
          decoration: const InputDecoration(hintText: 'Password'),
          obscureText: true,
        ),
        ElevatedButton(
          onPressed: () {
            // Handle email/password login
          },
          child: const Text('Login'),
        ),
        const Divider(),
        // Web3 wallet login
        const WalletConnectButton(),
      ],
    );
  }
}
```

## Wallet Adapter Pattern

The package includes a wallet adapter pattern for extensibility:

```dart
import 'package:web3/web3.dart';

// Create custom wallet adapter
class MyCustomWalletAdapter extends WalletAdapter {
  @override
  String get walletId => 'mycustomwallet';
  
  @override
  String get displayName => 'My Custom Wallet';
  
  @override
  String get iconUrl => 'https://example.com/icon.png';
  
  @override
  Future<bool> isInstalled() async {
    // Check if wallet is installed
    return true;
  }
  
  @override
  Future<WalletConnection?> connect({
    required String projectId,
    required String rpcUrl,
    required int chainId,
  }) async {
    // Implement connection logic
    throw UnimplementedError();
  }
  
  // Implement other methods...
}

// Register adapter
final registry = WalletAdapterRegistry();
registry.register(MetaMaskAdapter());
registry.register(TrustWalletAdapter());
registry.register(CoinbaseWalletAdapter());
registry.register(MyCustomWalletAdapter());

// Get available adapters
final available = await registry.getInstalledAdapters();
```

## Configuration

### Environment Variables

Set these in your `.env` file or app configuration:

```
WALLETCONNECT_PROJECT_ID=your_project_id_here
RPC_URL=https://eth-mainnet.g.alchemy.com/v2/your_key
CHAIN_ID=1
```

### Supported Networks

- Ethereum Mainnet (chainId: 1)
- Sepolia Testnet (chainId: 11155111)
- Polygon (chainId: 137)
- Arbitrum (chainId: 42161)
- Optimism (chainId: 10)

## Best Practices

### 1. Message Signing for Authentication

Always include a timestamp in the message to prevent replay attacks:

```dart
final message = 'Sign this message to authenticate: ${DateTime.now().millisecondsSinceEpoch}';
final signature = await walletService.signMessage(message);
```

### 2. Verify Signatures on Backend

Never trust signatures on the client. Always verify on your backend:

```dart
// Backend (e.g., Node.js with ethers.js)
const recoveredAddress = ethers.utils.verifyMessage(message, signature);
if (recoveredAddress.toLowerCase() === userAddress.toLowerCase()) {
  // Signature is valid
}
```

### 3. Handle Connection Errors

Always handle connection errors gracefully:

```dart
try {
  final connection = await walletService.connectWallet(
    walletType: WalletType.metaMask,
  );
} catch (e) {
  print('Connection failed: $e');
  // Show error to user
}
```

### 4. Cache Balance Data

Use Riverpod's caching to avoid excessive RPC calls:

```dart
// Automatically cached and refreshed
final balance = ref.watch(walletBalanceProvider(address));

// Manually refresh when needed
ref.refresh(walletBalanceProvider(address));
```

### 5. Secure Private Key Storage

Never store private keys in plain text. Use secure storage:

```dart
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

const storage = FlutterSecureStorage();

// Store
await storage.write(key: 'private_key', value: privateKey);

// Retrieve
final key = await storage.read(key: 'private_key');

// Delete
await storage.delete(key: 'private_key');
```

## Testing

### Unit Tests

```dart
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/mockito.dart';
import 'package:web3/web3.dart';

void main() {
  group('WalletService', () {
    test('should get wallet balance', () async {
      final walletService = WalletService(
        projectId: 'test_project_id',
        rpcUrl: 'http://localhost:8545',
        chainId: 1,
      );
      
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
import 'package:web3/web3.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  
  testWidgets('Wallet connection flow', (WidgetTester tester) async {
    // Test wallet connection UI
    await tester.pumpWidget(const MyApp());
    
    // Find and tap connect button
    await tester.tap(find.byType(WalletConnectButton));
    await tester.pumpAndSettle();
    
    // Verify wallet selection sheet appears
    expect(find.text('Select a Wallet'), findsOneWidget);
  });
}
```

## Troubleshooting

### WalletConnect Connection Issues

1. **Ensure Project ID is valid**: Get from <https://cloud.walletconnect.com>
2. **Check RPC URL**: Verify RPC endpoint is accessible
3. **Verify Chain ID**: Ensure chain ID matches your network

### Deep Linking Not Working

1. **Configure deep links in app**: Add to `AndroidManifest.xml` and `Info.plist`
2. **Test with adb**: `adb shell am start -W -a android.intent.action.VIEW -d "metamask://wc?uri=..."`
3. **Check wallet app**: Ensure wallet app is installed and supports deep linking

### Balance Not Updating

1. **Refresh provider**: `ref.refresh(walletBalanceProvider(address))`
2. **Check RPC rate limits**: Ensure RPC endpoint isn't rate limited
3. **Verify address format**: Address should be checksummed

## Resources

- [WalletConnect Documentation](https://docs.walletconnect.com/)
- [web3dart GitHub](https://github.com/simolus3/web3dart)
- [Ethereum JSON-RPC API](https://ethereum.org/en/developers/docs/apis/json-rpc/)
- [MetaMask Documentation](https://docs.metamask.io/)
- [Trust Wallet Documentation](https://developer.trustwallet.com/)

## License

This package is part of the Flutter Melos Monorepo boilerplate and follows the same license.
