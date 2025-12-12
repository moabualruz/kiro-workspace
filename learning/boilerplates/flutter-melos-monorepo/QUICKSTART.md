# Quick Start Guide

Get up and running with the Flutter monorepo in 5 minutes!

## Prerequisites

Before you begin, ensure you have:

- ✅ Flutter 3.24.0 or higher ([Install Flutter](https://docs.flutter.dev/get-started/install))
- ✅ Dart 3.5.0 or higher (comes with Flutter)
- ✅ Git
- ✅ A code editor (VS Code, Android Studio, or IntelliJ IDEA)

## Step 1: Install Melos

Melos is a tool for managing Dart/Flutter monorepos.

```bash
dart pub global activate melos
```

Verify installation:

```bash
melos --version
```

## Step 2: Clone and Bootstrap

```bash
# Clone the repository
git clone <repository-url>
cd flutter-monorepo

# Bootstrap the monorepo (install dependencies and link packages)
melos bootstrap
```

This will:

- Install dependencies for all packages
- Link local packages together
- Set up the workspace

## Step 3: Run an App

### Mobile App

```bash
# Navigate to mobile app
cd apps/mobile_app

# Run on connected device or emulator
flutter run
```

### Web App

```bash
# Navigate to web app
cd apps/web_app

# Run in Chrome
flutter run -d chrome
```

### Admin App

```bash
# Navigate to admin app
cd apps/admin_app

# Run in Chrome
flutter run -d chrome
```

## Step 4: Make Your First Change

Let's modify the welcome message:

1. Open `apps/mobile_app/lib/main.dart`
2. Find the text `'Welcome to Flutter Monorepo!'`
3. Change it to `'Hello from My Monorepo!'`
4. Save the file
5. Hot reload in your running app (press `r` in terminal or use IDE hot reload)

You should see the updated text immediately!

## Step 5: Run Tests

```bash
# Run all tests
melos test

# Run tests for a specific package
cd packages/core/ui_kit
flutter test
```

## Common Commands

### Development

```bash
# Bootstrap (run after cloning or adding packages)
melos bootstrap

# Clean all packages
melos clean

# Format code
melos format

# Analyze code
melos analyze

# Run all tests
melos test
```

### Code Generation

```bash
# Generate code (JSON serialization, GraphQL, etc.)
melos generate

# Watch for changes and regenerate
melos run generate:watch

# Generate localization files
melos run generate:l10n
```

### Building

```bash
# Build for Android
melos run build:android

# Build for iOS
melos run build:ios

# Build for web
melos run build:web

# Build for all mobile platforms
melos run build:mobile
```

## Project Structure

```
flutter-monorepo/
├── packages/
│   ├── core/              # Shared infrastructure
│   │   ├── api_client/    # REST & GraphQL client
│   │   ├── auth/          # Authentication
│   │   ├── storage/       # Local storage
│   │   ├── ui_kit/        # UI components
│   │   └── models/        # Data models
│   ├── features/          # Business features
│   └── overlays/          # Domain-specific features
└── apps/
    ├── mobile_app/        # Mobile app
    ├── web_app/           # Web app
    └── admin_app/         # Admin console
```

## Next Steps

### 1. Explore the Packages

- **api_client**: Learn how to make API requests
- **auth**: Understand OAuth2 PKCE authentication
- **storage**: Explore offline-first architecture
- **ui_kit**: Customize themes and components

### 2. Add a New Feature

Create a new feature package:

```bash
mkdir -p packages/features/my_feature/lib/src
cd packages/features/my_feature
```

Create `pubspec.yaml`:

```yaml
name: my_feature
description: My new feature
version: 1.0.0
publish_to: none

environment:
  sdk: '>=3.5.0 <4.0.0'
  flutter: '>=3.24.0'

dependencies:
  flutter:
    sdk: flutter
  
  # Core packages
  api_client:
    path: ../../core/api_client
  ui_kit:
    path: ../../core/ui_kit
```

Bootstrap:

```bash
cd ../../..
melos bootstrap
```

### 3. Customize Theming

Edit `packages/core/ui_kit/lib/src/theme/brand_config.dart`:

```dart
static const defaultBrand = BrandConfig(
  name: 'My Brand',
  primaryColor: Color(0xFF6200EE), // Your brand color
  fontFamily: 'Roboto',
);
```

### 4. Add Localization

Add a new language:

1. Create `apps/mobile_app/lib/l10n/app_fr.arb`
2. Add translations
3. Run `melos run generate:l10n`

### 5. Set Up CI/CD

Create `.github/workflows/ci.yml`:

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

## Troubleshooting

### Melos Bootstrap Fails

```bash
# Clear and retry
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

## Getting Help

- 📖 Read the [README](README.md) for detailed documentation
- 🏗️ Check [ARCHITECTURE.md](ARCHITECTURE.md) for design decisions
- 🤝 See [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines
- 🐛 Report issues on GitHub
- 💬 Ask questions in discussions

## Resources

- [Flutter Documentation](https://docs.flutter.dev/)
- [Melos Documentation](https://melos.invertase.dev/)
- [Riverpod Documentation](https://riverpod.dev/)
- [Material 3 Design](https://m3.material.io/)
- [Drift Documentation](https://drift.simonbinder.eu/)

---

**Happy coding! 🚀**
