import 'dart:convert';
import 'dart:math';
import 'package:crypto/crypto.dart';

/// PKCE (Proof Key for Code Exchange) generator
class PKCEGenerator {
  /// Generate PKCE code verifier and challenge
  static PKCEPair generate() {
    final codeVerifier = _generateCodeVerifier();
    final codeChallenge = _generateCodeChallenge(codeVerifier);

    return PKCEPair(
      codeVerifier: codeVerifier,
      codeChallenge: codeChallenge,
    );
  }

  /// Generate a random code verifier
  static String _generateCodeVerifier() {
    final random = Random.secure();
    final values = List<int>.generate(32, (i) => random.nextInt(256));
    return base64UrlEncode(values)
        .replaceAll('=', '')
        .replaceAll('+', '-')
        .replaceAll('/', '_');
  }

  /// Generate code challenge from verifier using SHA256
  static String _generateCodeChallenge(String verifier) {
    final bytes = utf8.encode(verifier);
    final digest = sha256.convert(bytes);
    return base64UrlEncode(digest.bytes)
        .replaceAll('=', '')
        .replaceAll('+', '-')
        .replaceAll('/', '_');
  }
}

/// PKCE code verifier and challenge pair
class PKCEPair {
  final String codeVerifier;
  final String codeChallenge;

  const PKCEPair({
    required this.codeVerifier,
    required this.codeChallenge,
  });
}
