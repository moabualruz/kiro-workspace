import 'package:oauth2/oauth2.dart' as oauth2;
import 'package:logger/logger.dart';
import 'token_storage.dart';
import 'models/auth_tokens.dart';
import 'models/user_info.dart';
import 'pkce_generator.dart';

/// Authentication service with OAuth2 PKCE support
class AuthService {
  final String authorizationEndpoint;
  final String tokenEndpoint;
  final String clientId;
  final String redirectUrl;
  final List<String> scopes;
  final TokenStorage _tokenStorage;
  final Logger _logger;

  oauth2.Client? _client;

  AuthService({
    required this.authorizationEndpoint,
    required this.tokenEndpoint,
    required this.clientId,
    required this.redirectUrl,
    required this.scopes,
    required TokenStorage tokenStorage,
    required Logger logger,
  })  : _tokenStorage = tokenStorage,
        _logger = logger;

  /// Check if user is authenticated
  Future<bool> isAuthenticated() async {
    final tokens = await _tokenStorage.getTokens();
    return tokens != null && !_isTokenExpired(tokens.accessToken);
  }

  /// Get authorization URL for OAuth2 PKCE flow
  Future<Uri> getAuthorizationUrl() async {
    final pkce = PKCEGenerator.generate();
    
    // Store code verifier for later use
    await _tokenStorage.saveCodeVerifier(pkce.codeVerifier);

    final grant = oauth2.AuthorizationCodeGrant(
      clientId,
      Uri.parse(authorizationEndpoint),
      Uri.parse(tokenEndpoint),
    );

    return grant.getAuthorizationUrl(
      Uri.parse(redirectUrl),
      scopes: scopes,
      codeChallenge: pkce.codeChallenge,
      codeChallengeMethod: 'S256',
    );
  }

  /// Handle authorization callback and exchange code for tokens
  Future<AuthTokens> handleAuthorizationResponse(Uri responseUrl) async {
    try {
      final code = responseUrl.queryParameters['code'];
      if (code == null) {
        throw Exception('Authorization code not found in response');
      }

      final codeVerifier = await _tokenStorage.getCodeVerifier();
      if (codeVerifier == null) {
        throw Exception('Code verifier not found');
      }

      // Exchange authorization code for tokens
      final response = await oauth2.AuthorizationCodeGrant(
        clientId,
        Uri.parse(authorizationEndpoint),
        Uri.parse(tokenEndpoint),
      ).handleAuthorizationResponse(responseUrl.queryParameters);

      _client = response;

      final tokens = AuthTokens(
        accessToken: response.credentials.accessToken,
        refreshToken: response.credentials.refreshToken,
        expiresAt: response.credentials.expiration,
      );

      await _tokenStorage.saveTokens(tokens);
      await _tokenStorage.clearCodeVerifier();

      _logger.i('Authentication successful');
      return tokens;
    } catch (e) {
      _logger.e('Authentication error: $e');
      rethrow;
    }
  }

  /// Refresh access token
  Future<AuthTokens> refreshToken() async {
    try {
      final tokens = await _tokenStorage.getTokens();
      if (tokens == null || tokens.refreshToken == null) {
        throw Exception('No refresh token available');
      }

      final credentials = oauth2.Credentials(
        tokens.accessToken,
        refreshToken: tokens.refreshToken,
        tokenEndpoint: Uri.parse(tokenEndpoint),
      );

      final refreshedCredentials = await credentials.refresh(
        identifier: clientId,
      );

      final newTokens = AuthTokens(
        accessToken: refreshedCredentials.accessToken,
        refreshToken: refreshedCredentials.refreshToken,
        expiresAt: refreshedCredentials.expiration,
      );

      await _tokenStorage.saveTokens(newTokens);

      _logger.i('Token refreshed successfully');
      return newTokens;
    } catch (e) {
      _logger.e('Token refresh error: $e');
      rethrow;
    }
  }

  /// Get current access token
  Future<String?> getAccessToken() async {
    final tokens = await _tokenStorage.getTokens();
    if (tokens == null) return null;

    // Check if token is expired and refresh if needed
    if (_isTokenExpired(tokens.accessToken) && tokens.refreshToken != null) {
      final newTokens = await refreshToken();
      return newTokens.accessToken;
    }

    return tokens.accessToken;
  }

  /// Get user info from token (decode JWT)
  Future<UserInfo?> getUserInfo() async {
    final token = await getAccessToken();
    if (token == null) return null;

    try {
      // In a real implementation, decode the JWT token
      // For now, return a placeholder
      return UserInfo(
        id: 'user-id',
        email: 'user@example.com',
        name: 'User Name',
      );
    } catch (e) {
      _logger.e('Error decoding user info: $e');
      return null;
    }
  }

  /// Sign out
  Future<void> signOut() async {
    await _tokenStorage.clearTokens();
    _client = null;
    _logger.i('User signed out');
  }

  /// Check if token is expired
  bool _isTokenExpired(String token) {
    // In a real implementation, decode JWT and check expiration
    // For now, return false
    return false;
  }
}
