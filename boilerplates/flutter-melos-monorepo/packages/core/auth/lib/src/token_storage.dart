import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'dart:convert';
import 'models/auth_tokens.dart';

/// Secure storage for authentication tokens
class TokenStorage {
  final FlutterSecureStorage _storage;

  static const _accessTokenKey = 'access_token';
  static const _refreshTokenKey = 'refresh_token';
  static const _expiresAtKey = 'expires_at';
  static const _codeVerifierKey = 'code_verifier';

  TokenStorage({FlutterSecureStorage? storage})
      : _storage = storage ?? const FlutterSecureStorage();

  /// Save authentication tokens
  Future<void> saveTokens(AuthTokens tokens) async {
    await _storage.write(key: _accessTokenKey, value: tokens.accessToken);
    if (tokens.refreshToken != null) {
      await _storage.write(key: _refreshTokenKey, value: tokens.refreshToken);
    }
    if (tokens.expiresAt != null) {
      await _storage.write(
        key: _expiresAtKey,
        value: tokens.expiresAt!.toIso8601String(),
      );
    }
  }

  /// Get authentication tokens
  Future<AuthTokens?> getTokens() async {
    final accessToken = await _storage.read(key: _accessTokenKey);
    if (accessToken == null) return null;

    final refreshToken = await _storage.read(key: _refreshTokenKey);
    final expiresAtStr = await _storage.read(key: _expiresAtKey);
    final expiresAt = expiresAtStr != null ? DateTime.parse(expiresAtStr) : null;

    return AuthTokens(
      accessToken: accessToken,
      refreshToken: refreshToken,
      expiresAt: expiresAt,
    );
  }

  /// Clear authentication tokens
  Future<void> clearTokens() async {
    await _storage.delete(key: _accessTokenKey);
    await _storage.delete(key: _refreshTokenKey);
    await _storage.delete(key: _expiresAtKey);
  }

  /// Save PKCE code verifier
  Future<void> saveCodeVerifier(String codeVerifier) async {
    await _storage.write(key: _codeVerifierKey, value: codeVerifier);
  }

  /// Get PKCE code verifier
  Future<String?> getCodeVerifier() async {
    return await _storage.read(key: _codeVerifierKey);
  }

  /// Clear PKCE code verifier
  Future<void> clearCodeVerifier() async {
    await _storage.delete(key: _codeVerifierKey);
  }
}
