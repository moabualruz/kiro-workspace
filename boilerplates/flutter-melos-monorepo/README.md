# Flutter + Melos Monorepo Boilerplate

A production-ready Flutter monorepo managed with Melos, featuring Material 3 theming, offline-first architecture, multi-tenant support, and comprehensive observability.

## Features

- 🎨 **Material 3 Theming** - Modern design system with design tokens
- 🏢 **Multi-Tenant Support** - Tenant-aware API clients and storage
- 📱 **Cross-Platform** - Web, mobile (iOS/Android), and desktop (Windows/macOS/Linux)
- 🔄 **Offline-First** - SQLite with drift for local storage and sync queues
- 🔐 **OAuth2 PKCE Authentication** - Secure authentication for public clients
- 🌐 **Web3 Integration** - WalletConnect v2, wallet signatures, and blockchain interaction
- 🎨 **White-Label Theming** - Runtime branding configuration
- 🌍 **Internationalization** - ARB localization with l10n generation
- 📊 **Observability** - OpenTelemetry and Sentry integration
- 🔌 **GraphQL & REST** - Dual API support with code generation
- 🧪 **Testing** - Widget tests and integration tests
- 🚀 **State Management** - Riverpod (with Bloc alternative guidance)

## Architecture

### Package Structure

```
flutter-monorepo/
├── packages/
│   ├── core/                    # Core packages (shared across all apps)
│   │   ├── api_client/          # REST & GraphQL client
│   │   ├── auth/                # OAuth2 PKCE authentication
│   │   ├── storage/             # Drift (SQLite) offline storage
│   │   ├── models/              # Shared data models
│   │   ├── ui_kit/              # Material 3 UI components & theming
│   │   └── web3/                # Web3 integration (WalletConnect, blockchain)
│   ├── features/                # Feature packages (domain-specific)
│   │   ├── dashboard/
│   │   ├── settings/
│   │   └── profile/
│   └── overlays/                # Domain-specific overlays (optional)
│       ├── healthcare/          # Healthcare-specific features
│       ├── education/           # Education-specific features
│       └── ecommerce/           # E-commerce-specific features
└── apps/
    ├── mobile_app/              # Mobile app (iOS & Android)
    ├── web_app/                 # Web app
    └── admin_app/               # Admin console (web)
```

### Core Packages

#### api_client

- **REST Client**: Dio-based HTTP client with interceptors
- **GraphQL Client**: GraphQL Flutter with code generation support
- **Interceptors**: Auth, tenant, and logging interceptors
- **Error Handling**: Unified API response and error models

#### auth

- **OAuth2 PKCE**: Secure authentication flow for public clients
- **Token Management**: Secure storage with flutter_secure_storage
- **Token Refresh**: Automatic token refresh handling
- **User Info**: JWT decoding and user information extraction

#### storage

- **Drift (SQLite)**: Type-safe SQL database
- **Offline-First**: Local-first data persistence
- **Sync Queue**: Queue operations for background sync
- **Conflict Resolution**: Last-write-wins strategy (customizable)

#### ui_kit

- **Material 3**: Modern design system
- **Design Tokens**: Consistent spacing, sizing, and elevation
- **White-Label Theming**: Runtime brand configuration
- **Reusable Widgets**: Buttons, cards, inputs, and more

#### web3

- **WalletConnect v2**: Connect to MetaMask, Trust Wallet, Coinbase Wallet
- **Wallet Signatures**: Sign messages for authentication
- **Transaction Signing**: Send transactions to blockchain
- **Balance & NFT Display**: Show wallet assets
- **Hybrid Authentication**: Support Web2 and Web3 auth modes
- **Wallet Adapters**: Extensible adapter pattern for wallet support

## Getting Started

### Prerequisites

- Flutter 3.24.0 or higher
- Dart 3.5.0 or higher
- Melos 6.1.0 or higher

### Installation

1. **Install Melos globally**:

   ```bash
   dart pub global activate melos
   ```

2. **Clone the repository**:

   ```bash
   git clone <repository-url>
   cd flutter-monorepo
   ```

3. **Bootstrap the monorepo**:

   ```bash
   melos bootstrap
   ```

   This will:
   - Install dependencies for all packages
   - Link local packages together
   - Generate necessary files

## Melos Commands

### Development

```bash
# Bootstrap all packages (run after cloning or adding new packages)
melos bootstrap

# Get dependencies for all packages
melos get

# Clean all packages
melos clean

# Analyze all packages
melos analyze

# Format all Dart files
melos format

# Check formatting without modifying files
melos run format:check
```

### Testing

```bash
# Run all tests
melos test

# Run tests with coverage
melos run test:coverage

# Run widget tests only
melos run test:widget

# Run integration tests
melos run test:integration
```

### Code Generation

```bash
# Generate code for all packages (JSON serialization, GraphQL, etc.)
melos generate

# Watch and generate code on file changes
melos run generate:watch

# Generate GraphQL code only
melos run generate:graphql

# Generate localization files
melos run generate:l10n
```

### Building

```bash
# Build web apps
melos run build:web

# Build Android APKs
melos run build:android

# Build iOS apps (no codesign)
melos run build:ios

# Build Windows apps
melos run build:windows

# Build macOS apps
melos run build:macos

# Build Linux apps
melos run build:linux

# Build all mobile platforms
melos run build:mobile
```

### CI/CD

```bash
# Run all CI checks (format, analyze, test)
melos run ci
```

## State Management

### Riverpod (Recommended)

This boilerplate uses **Riverpod** as the primary state management solution. Riverpod offers:

- ✅ Compile-time safety
- ✅ No BuildContext required
- ✅ Easy testing
- ✅ Minimal boilerplate
- ✅ Great for large apps

**Example Provider**:

```dart
import 'package:flutter_riverpod/flutter_riverpod.dart';

// Simple state provider
final counterProvider = StateProvider<int>((ref) => 0);

// Async data provider
final userProvider = FutureProvider<User>((ref) async {
  final authService = ref.watch(authServiceProvider);
  return await authService.getCurrentUser();
});

// Usage in widget
class MyWidget extends ConsumerWidget {
  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final counter = ref.watch(counterProvider);
    
    return Text('Count: $counter');
  }
}
```

### Bloc Alternative

If you prefer **Bloc** for its explicit event-driven architecture:

**Add dependencies**:

```yaml
dependencies:
  flutter_bloc: ^8.1.6
  bloc: ^8.1.4
```

**Example Bloc**:

```dart
// Events
abstract class CounterEvent {}
class Increment extends CounterEvent {}
class Decrement extends CounterEvent {}

// State
class CounterState {
  final int count;
  CounterState(this.count);
}

// Bloc
class CounterBloc extends Bloc<CounterEvent, CounterState> {
  CounterBloc() : super(CounterState(0)) {
    on<Increment>((event, emit) => emit(CounterState(state.count + 1)));
    on<Decrement>((event, emit) => emit(CounterState(state.count - 1)));
  }
}

// Usage in widget
class MyWidget extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    return BlocBuilder<CounterBloc, CounterState>(
      builder: (context, state) {
        return Text('Count: ${state.count}');
      },
    );
  }
}
```

**When to use Bloc**:

- Large teams needing strict architecture
- Complex business logic with many events
- Need for explicit event tracking and debugging
- Preference for separation of concerns

**When to use Riverpod**:

- Faster development velocity
- Less boilerplate
- Simpler state management needs
- Better compile-time safety

## White-Label Theming

### Runtime Brand Configuration

```dart
// Define brand configuration
final brand = BrandConfig(
  name: 'My Brand',
  primaryColor: Color(0xFF6200EE),
  logoUrl: 'https://example.com/logo.png',
  fontFamily: 'Roboto',
  customProperties: {
    'accentColor': '#03DAC6',
    'tagline': 'Your tagline here',
  },
);

// Apply theme
MaterialApp(
  theme: AppTheme.light(brand),
  darkTheme: AppTheme.dark(brand),
  themeMode: ThemeMode.system,
  // ...
);
```

### Loading Brand from API

```dart
// Fetch brand configuration from API
final brandProvider = FutureProvider<BrandConfig>((ref) async {
  final apiClient = ref.watch(apiClientProvider);
  final response = await apiClient.get('/api/tenant/branding');
  return BrandConfig.fromJson(response.data);
});

// Use in app
class MyApp extends ConsumerWidget {
  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final brandAsync = ref.watch(brandProvider);
    
    return brandAsync.when(
      data: (brand) => MaterialApp(
        theme: AppTheme.light(brand),
        darkTheme: AppTheme.dark(brand),
        // ...
      ),
      loading: () => CircularProgressIndicator(),
      error: (err, stack) => ErrorWidget(err),
    );
  }
}
```

## Offline-First Architecture

### Sync Queue Pattern

```dart
// Add operation to sync queue
await syncQueueManager.addOperation(
  SyncOperationModel.create(
    entityType: 'note',
    entityId: 'note-123',
    data: jsonEncode(noteData),
  ),
);

// Process sync queue when online
final pendingOps = await syncQueueManager.getPendingOperations();
for (final op in pendingOps) {
  try {
    // Sync with server
    await apiClient.post('/api/sync', data: op.data);
    
    // Mark as synced
    await syncQueueManager.markAsSynced(op.id);
  } catch (e) {
    // Handle sync error (retry later)
  }
}
```

### Conflict Resolution

The default strategy is **last-write-wins**. For custom conflict resolution:

```dart
// Custom conflict resolution
Future<void> syncWithConflictResolution(SyncOperation op) async {
  try {
    await apiClient.post('/api/sync', data: op.data);
  } on ConflictException catch (e) {
    // Server has newer version
    final serverData = e.serverData;
    final localData = op.data;
    
    // Option 1: Server wins
    await saveLocalData(serverData);
    
    // Option 2: Client wins
    await apiClient.post('/api/sync', data: localData, force: true);
    
    // Option 3: Merge
    final merged = mergeData(localData, serverData);
    await apiClient.post('/api/sync', data: merged);
  }
}
```

## Internationalization

### Setup

1. **Create ARB files** in `lib/l10n/`:

   ```
   lib/l10n/
   ├── app_en.arb
   ├── app_es.arb
   └── app_fr.arb
   ```

2. **Add l10n configuration** to `pubspec.yaml`:

   ```yaml
   flutter:
     generate: true
   ```

3. **Create `l10n.yaml`**:

   ```yaml
   arb-dir: lib/l10n
   template-arb-file: app_en.arb
   output-localization-file: app_localizations.dart
   ```

4. **Generate localization files**:

   ```bash
   melos run generate:l10n
   ```

### Usage

```dart
import 'package:flutter_gen/gen_l10n/app_localizations.dart';

// In widget
Text(AppLocalizations.of(context)!.helloWorld)
```

## Observability

### Sentry Integration

```dart
// Initialize Sentry
await SentryFlutter.init(
  (options) {
    options.dsn = 'YOUR_SENTRY_DSN';
    options.tracesSampleRate = 1.0;
    options.environment = 'production';
  },
  appRunner: () => runApp(MyApp()),
);

// Capture errors
try {
  // Your code
} catch (e, stackTrace) {
  await Sentry.captureException(e, stackTrace: stackTrace);
}
```

### OpenTelemetry (Future Enhancement)

OpenTelemetry support can be added for distributed tracing:

```yaml
dependencies:
  opentelemetry: ^0.18.0
```

## Web3 Integration

### Wallet Connection

```dart
import 'package:web3/web3.dart';

// Connect wallet
final walletService = ref.read(walletServiceProvider);
final connection = await walletService.connectWallet(
  walletType: WalletType.metaMask,
);

// Get balance
final balance = await walletService.getWalletBalanceInEther(
  connection.address,
);
```

### Wallet Authentication

```dart
// Sign message for authentication
final message = 'Sign to login: ${DateTime.now().millisecondsSinceEpoch}';
final signature = await walletService.signMessage(message);

// Verify on backend and issue JWT token
```

### UI Components

```dart
// Connect button with wallet selection
WalletConnectButton(
  onConnected: () => print('Connected'),
  onError: () => print('Error'),
)

// Display balance
WalletBalanceWidget()

// Display NFTs
NFTGalleryWidget(crossAxisCount: 2)
```

### Hybrid Authentication

Support both traditional (email/password) and Web3 (wallet) authentication:

```dart
final authMode = AuthMode.hybrid; // web2, web3, or hybrid
```

For detailed Web3 integration guide, see [WEB3-INTEGRATION.md](WEB3-INTEGRATION.md).

## Multi-Tenant Support

### Tenant Context

```dart
// Set tenant ID in API client
final apiClient = RestClient(
  baseUrl: 'https://api.example.com',
  logger: logger,
  tenantId: 'tenant-123',
);

// Tenant ID is automatically added to all requests via TenantInterceptor
// Header: X-Tenant-ID: tenant-123
```

### Tenant-Aware Storage

```dart
// Store data with tenant context
await database.into(database.notes).insert(
  NotesCompanion.insert(
    tenantId: currentTenantId,
    title: 'My Note',
    content: 'Note content',
  ),
);

// Query data for current tenant
final notes = await (database.select(database.notes)
      ..where((tbl) => tbl.tenantId.equals(currentTenantId)))
    .get();
```

## Testing

### Widget Tests

```dart
testWidgets('PrimaryButton displays label', (tester) async {
  await tester.pumpWidget(
    MaterialApp(
      home: Scaffold(
        body: PrimaryButton(
          label: 'Click Me',
          onPressed: () {},
        ),
      ),
    ),
  );

  expect(find.text('Click Me'), findsOneWidget);
});
```

### Integration Tests

```dart
void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('Login flow', (tester) async {
    app.main();
    await tester.pumpAndSettle();

    // Enter credentials
    await tester.enterText(find.byKey(Key('email')), 'user@example.com');
    await tester.enterText(find.byKey(Key('password')), 'password');

    // Tap login button
    await tester.tap(find.byKey(Key('login')));
    await tester.pumpAndSettle();

    // Verify navigation to home
    expect(find.text('Home'), findsOneWidget);
  });
}
```

## CI/CD Integration

### GitHub Actions Example

```yaml
name: CI

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: subosito/flutter-action@v2
        with:
          flutter-version: '3.24.0'
      
      - name: Install Melos
        run: dart pub global activate melos
      
      - name: Run CI checks
        run: melos run ci
```

## Project Organization Best Practices

### When to Create a New Package

Create a new package when:

- ✅ Code is reusable across multiple apps
- ✅ You want to enforce clear boundaries
- ✅ The feature is domain-specific (e.g., healthcare, education)
- ✅ You need independent versioning

### Package vs Feature

- **Core Packages** (`packages/core/`): Shared infrastructure (API, auth, storage, UI)
- **Feature Packages** (`packages/features/`): Business features (dashboard, profile, settings)
- **Overlay Packages** (`packages/overlays/`): Domain-specific features (healthcare, education)

### Dependency Rules

- ✅ Apps can depend on any package
- ✅ Feature packages can depend on core packages
- ✅ Core packages should NOT depend on feature packages
- ✅ Overlay packages can depend on core and feature packages

## Troubleshooting

### Melos Bootstrap Fails

```bash
# Clear pub cache and retry
melos clean
melos bootstrap
```

### Code Generation Issues

```bash
# Clean and regenerate
melos clean
melos bootstrap
melos generate
```

### Platform-Specific Issues

**iOS**:

```bash
cd apps/mobile_app/ios
pod install
```

**Android**:

```bash
cd apps/mobile_app/android
./gradlew clean
```

## Contributing

1. Create a feature branch
2. Make your changes
3. Run `melos run ci` to ensure all checks pass
4. Submit a pull request

## License

MIT License - see LICENSE file for details

## Resources

- [Flutter Documentation](https://docs.flutter.dev/)
- [Melos Documentation](https://melos.invertase.dev/)
- [Riverpod Documentation](https://riverpod.dev/)
- [Material 3 Design](https://m3.material.io/)
- [Drift Documentation](https://drift.simonbinder.eu/)
