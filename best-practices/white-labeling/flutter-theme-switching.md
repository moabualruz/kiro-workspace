# Flutter Theme Switching Implementation

## Overview

This guide covers implementing dynamic theme switching in Flutter applications using Material 3, design tokens, and runtime configuration. Supports both light and dark modes with tenant-specific branding.

## Material 3 Theme Setup

### Define Design Tokens

Create a centralized token system using Flutter's ThemeExtension:

```dart
// lib/theme/design_tokens.dart

class DesignTokens extends ThemeExtension<DesignTokens> {
  final Color primary;
  final Color secondary;
  final Color tertiary;
  final Color error;
  final Color surface;
  final Color background;
  
  final double borderRadiusSmall;
  final double borderRadiusMedium;
  final double borderRadiusLarge;
  
  final double spacingUnit;
  final EdgeInsets paddingSmall;
  final EdgeInsets paddingMedium;
  final EdgeInsets paddingLarge;
  
  final TextStyle headingLarge;
  final TextStyle headingMedium;
  final TextStyle bodyLarge;
  final TextStyle bodyMedium;
  final TextStyle labelSmall;

  DesignTokens({
    required this.primary,
    required this.secondary,
    required this.tertiary,
    required this.error,
    required this.surface,
    required this.background,
    required this.borderRadiusSmall,
    required this.borderRadiusMedium,
    required this.borderRadiusLarge,
    required this.spacingUnit,
    required this.paddingSmall,
    required this.paddingMedium,
    required this.paddingLarge,
    required this.headingLarge,
    required this.headingMedium,
    required this.bodyLarge,
    required this.bodyMedium,
    required this.labelSmall,
  });

  @override
  DesignTokens copyWith({
    Color? primary,
    Color? secondary,
    Color? tertiary,
    Color? error,
    Color? surface,
    Color? background,
    double? borderRadiusSmall,
    double? borderRadiusMedium,
    double? borderRadiusLarge,
    double? spacingUnit,
    EdgeInsets? paddingSmall,
    EdgeInsets? paddingMedium,
    EdgeInsets? paddingLarge,
    TextStyle? headingLarge,
    TextStyle? headingMedium,
    TextStyle? bodyLarge,
    TextStyle? bodyMedium,
    TextStyle? labelSmall,
  }) {
    return DesignTokens(
      primary: primary ?? this.primary,
      secondary: secondary ?? this.secondary,
      tertiary: tertiary ?? this.tertiary,
      error: error ?? this.error,
      surface: surface ?? this.surface,
      background: background ?? this.background,
      borderRadiusSmall: borderRadiusSmall ?? this.borderRadiusSmall,
      borderRadiusMedium: borderRadiusMedium ?? this.borderRadiusMedium,
      borderRadiusLarge: borderRadiusLarge ?? this.borderRadiusLarge,
      spacingUnit: spacingUnit ?? this.spacingUnit,
      paddingSmall: paddingSmall ?? this.paddingSmall,
      paddingMedium: paddingMedium ?? this.paddingMedium,
      paddingLarge: paddingLarge ?? this.paddingLarge,
      headingLarge: headingLarge ?? this.headingLarge,
      headingMedium: headingMedium ?? this.headingMedium,
      bodyLarge: bodyLarge ?? this.bodyLarge,
      bodyMedium: bodyMedium ?? this.bodyMedium,
      labelSmall: labelSmall ?? this.labelSmall,
    );
  }

  @override
  DesignTokens lerp(DesignTokens? other, double t) {
    if (other is! DesignTokens) {
      return this;
    }
    return DesignTokens(
      primary: Color.lerp(primary, other.primary, t) ?? primary,
      secondary: Color.lerp(secondary, other.secondary, t) ?? secondary,
      tertiary: Color.lerp(tertiary, other.tertiary, t) ?? tertiary,
      error: Color.lerp(error, other.error, t) ?? error,
      surface: Color.lerp(surface, other.surface, t) ?? surface,
      background: Color.lerp(background, other.background, t) ?? background,
      borderRadiusSmall: lerpDouble(borderRadiusSmall, other.borderRadiusSmall, t) ?? borderRadiusSmall,
      borderRadiusMedium: lerpDouble(borderRadiusMedium, other.borderRadiusMedium, t) ?? borderRadiusMedium,
      borderRadiusLarge: lerpDouble(borderRadiusLarge, other.borderRadiusLarge, t) ?? borderRadiusLarge,
      spacingUnit: lerpDouble(spacingUnit, other.spacingUnit, t) ?? spacingUnit,
      paddingSmall: EdgeInsets.lerp(paddingSmall, other.paddingSmall, t) ?? paddingSmall,
      paddingMedium: EdgeInsets.lerp(paddingMedium, other.paddingMedium, t) ?? paddingMedium,
      paddingLarge: EdgeInsets.lerp(paddingLarge, other.paddingLarge, t) ?? paddingLarge,
      headingLarge: TextStyle.lerp(headingLarge, other.headingLarge, t) ?? headingLarge,
      headingMedium: TextStyle.lerp(headingMedium, other.headingMedium, t) ?? headingMedium,
      bodyLarge: TextStyle.lerp(bodyLarge, other.bodyLarge, t) ?? bodyLarge,
      bodyMedium: TextStyle.lerp(bodyMedium, other.bodyMedium, t) ?? bodyMedium,
      labelSmall: TextStyle.lerp(labelSmall, other.labelSmall, t) ?? labelSmall,
    );
  }
}
```

### Create Theme Factory

```dart
// lib/theme/theme_factory.dart

class ThemeFactory {
  static ThemeData createLightTheme(DesignTokens tokens) {
    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.light,
      colorScheme: ColorScheme.light(
        primary: tokens.primary,
        secondary: tokens.secondary,
        tertiary: tokens.tertiary,
        error: tokens.error,
        surface: tokens.surface,
        background: tokens.background,
      ),
      extensions: [tokens],
      textTheme: TextTheme(
        headlineLarge: tokens.headingLarge,
        headlineMedium: tokens.headingMedium,
        bodyLarge: tokens.bodyLarge,
        bodyMedium: tokens.bodyMedium,
        labelSmall: tokens.labelSmall,
      ),
    );
  }

  static ThemeData createDarkTheme(DesignTokens tokens) {
    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.dark,
      colorScheme: ColorScheme.dark(
        primary: tokens.primary,
        secondary: tokens.secondary,
        tertiary: tokens.tertiary,
        error: tokens.error,
        surface: tokens.surface,
        background: tokens.background,
      ),
      extensions: [tokens],
      textTheme: TextTheme(
        headlineLarge: tokens.headingLarge,
        headlineMedium: tokens.headingMedium,
        bodyLarge: tokens.bodyLarge,
        bodyMedium: tokens.bodyMedium,
        labelSmall: tokens.labelSmall,
      ),
    );
  }
}
```

## Theme State Management

### Using Riverpod

```dart
// lib/providers/theme_provider.dart

import 'package:flutter_riverpod/flutter_riverpod.dart';

final themeNotifierProvider = StateNotifierProvider<ThemeNotifier, ThemeState>(
  (ref) => ThemeNotifier(ref.watch(themeRepositoryProvider)),
);

class ThemeState {
  final ThemeData lightTheme;
  final ThemeData darkTheme;
  final Brightness brightness;
  final bool isLoading;
  final String? error;

  ThemeState({
    required this.lightTheme,
    required this.darkTheme,
    required this.brightness,
    this.isLoading = false,
    this.error,
  });

  ThemeData get currentTheme =>
      brightness == Brightness.light ? lightTheme : darkTheme;
}

class ThemeNotifier extends StateNotifier<ThemeState> {
  final ThemeRepository _repository;

  ThemeNotifier(this._repository)
      : super(ThemeState(
          lightTheme: ThemeFactory.createLightTheme(_defaultTokens),
          darkTheme: ThemeFactory.createDarkTheme(_defaultTokens),
          brightness: Brightness.light,
        )) {
    _initialize();
  }

  Future<void> _initialize() async {
    try {
      state = state.copyWith(isLoading: true);
      final theme = await _repository.getActiveTheme();
      _applyTheme(theme);
    } catch (e) {
      state = state.copyWith(error: e.toString());
    } finally {
      state = state.copyWith(isLoading: false);
    }
  }

  Future<void> switchTheme(String themeId) async {
    try {
      state = state.copyWith(isLoading: true);
      final theme = await _repository.getTheme(themeId);
      _applyTheme(theme);
      await _repository.setActiveTheme(themeId);
    } catch (e) {
      state = state.copyWith(error: e.toString());
    } finally {
      state = state.copyWith(isLoading: false);
    }
  }

  Future<void> toggleBrightness() async {
    final newBrightness = state.brightness == Brightness.light
        ? Brightness.dark
        : Brightness.light;
    state = state.copyWith(brightness: newBrightness);
    await _repository.setBrightness(newBrightness);
  }

  void _applyTheme(ThemeModel themeModel) {
    final tokens = _tokensFromModel(themeModel);
    state = state.copyWith(
      lightTheme: ThemeFactory.createLightTheme(tokens),
      darkTheme: ThemeFactory.createDarkTheme(tokens),
    );
  }

  DesignTokens _tokensFromModel(ThemeModel model) {
    // Convert API response to design tokens
    return DesignTokens(
      primary: Color(int.parse(model.colors['primary']!)),
      secondary: Color(int.parse(model.colors['secondary']!)),
      // ... other tokens
    );
  }
}

final _defaultTokens = DesignTokens(
  primary: const Color(0xFF007AFF),
  secondary: const Color(0xFF5AC8FA),
  // ... other defaults
);
```

### Using BLoC (Alternative)

```dart
// lib/bloc/theme_bloc.dart

class ThemeBloc extends Bloc<ThemeEvent, ThemeState> {
  final ThemeRepository _repository;

  ThemeBloc(this._repository) : super(ThemeInitial()) {
    on<LoadThemeEvent>(_onLoadTheme);
    on<SwitchThemeEvent>(_onSwitchTheme);
    on<ToggleBrightnessEvent>(_onToggleBrightness);
  }

  Future<void> _onLoadTheme(LoadThemeEvent event, Emitter<ThemeState> emit) async {
    emit(ThemeLoading());
    try {
      final theme = await _repository.getActiveTheme();
      emit(ThemeLoaded(theme: theme));
    } catch (e) {
      emit(ThemeError(message: e.toString()));
    }
  }

  Future<void> _onSwitchTheme(SwitchThemeEvent event, Emitter<ThemeState> emit) async {
    try {
      final theme = await _repository.getTheme(event.themeId);
      await _repository.setActiveTheme(event.themeId);
      emit(ThemeLoaded(theme: theme));
    } catch (e) {
      emit(ThemeError(message: e.toString()));
    }
  }

  Future<void> _onToggleBrightness(ToggleBrightnessEvent event, Emitter<ThemeState> emit) async {
    if (state is ThemeLoaded) {
      final currentState = state as ThemeLoaded;
      final newBrightness = currentState.brightness == Brightness.light
          ? Brightness.dark
          : Brightness.light;
      await _repository.setBrightness(newBrightness);
      emit(currentState.copyWith(brightness: newBrightness));
    }
  }
}
```

## Theme Loading from API

```dart
// lib/services/theme_service.dart

class ThemeService {
  final ApiClient _apiClient;
  final LocalStorage _localStorage;

  Future<ThemeModel> loadThemeFromApi() async {
    try {
      final response = await _apiClient.get('/api/themes/active');
      final theme = ThemeModel.fromJson(response);
      
      // Cache locally
      await _localStorage.saveTheme(theme);
      
      return theme;
    } catch (e) {
      // Fallback to cached theme
      return _localStorage.getTheme() ?? _defaultTheme();
    }
  }

  Future<List<ThemeModel>> loadAvailableThemes() async {
    final response = await _apiClient.get('/api/themes/available');
    return (response as List)
        .map((json) => ThemeModel.fromJson(json))
        .toList();
  }

  Future<void> activateTheme(String themeId) async {
    await _apiClient.post('/api/themes/$themeId/activate');
  }
}
```

## Application Setup

```dart
// lib/main.dart

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  
  // Initialize providers
  final container = ProviderContainer();
  
  runApp(
    UncontrolledProviderScope(
      container: container,
      child: const MyApp(),
    ),
  );
}

class MyApp extends ConsumerWidget {
  const MyApp({Key? key}) : super(key: key);

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final themeState = ref.watch(themeNotifierProvider);

    return MaterialApp(
      title: 'Multi-Tenant App',
      theme: themeState.currentTheme,
      darkTheme: themeState.darkTheme,
      themeMode: themeState.brightness == Brightness.light
          ? ThemeMode.light
          : ThemeMode.dark,
      home: const HomePage(),
    );
  }
}
```

## Theme Switching UI

```dart
// lib/widgets/theme_switcher.dart

class ThemeSwitcher extends ConsumerWidget {
  const ThemeSwitcher({Key? key}) : super(key: key);

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final themeState = ref.watch(themeNotifierProvider);
    final availableThemes = ref.watch(availableThemesProvider);

    return availableThemes.when(
      data: (themes) => PopupMenuButton<String>(
        onSelected: (themeId) {
          ref.read(themeNotifierProvider.notifier).switchTheme(themeId);
        },
        itemBuilder: (context) => themes
            .map((theme) => PopupMenuItem(
              value: theme.id,
              child: Text(theme.name),
            ))
            .toList(),
        child: const Icon(Icons.palette),
      ),
      loading: () => const CircularProgressIndicator(),
      error: (error, stack) => const Icon(Icons.error),
    );
  }
}

class BrightnessSwitcher extends ConsumerWidget {
  const BrightnessSwitcher({Key? key}) : super(key: key);

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final themeState = ref.watch(themeNotifierProvider);
    final isDark = themeState.brightness == Brightness.dark;

    return IconButton(
      icon: Icon(isDark ? Icons.light_mode : Icons.dark_mode),
      onPressed: () {
        ref.read(themeNotifierProvider.notifier).toggleBrightness();
      },
    );
  }
}
```

## Best Practices

1. **Lazy Load Themes**: Load themes on demand, not at startup
2. **Cache Locally**: Store active theme locally for offline support
3. **Smooth Transitions**: Use AnimatedTheme for smooth theme transitions
4. **Accessibility**: Ensure sufficient contrast in all themes
5. **Test Themes**: Test all themes in both light and dark modes
6. **Performance**: Minimize theme switching overhead
7. **Fallback Theme**: Always have a default theme if loading fails

## References

- [Flutter Material 3 Documentation](https://docs.flutter.dev/ui/design-systems/material)
- [Flutter ThemeExtension](https://api.flutter.dev/flutter/material/ThemeExtension-class.html)
- [Riverpod State Management](https://riverpod.dev/)
- [BLoC Pattern](https://bloclibrary.dev/)
