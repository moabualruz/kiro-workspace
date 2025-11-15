import 'dart:async';
import 'dart:convert';
import 'package:http/http.dart' as http;

/// HTTP client for {{ServiceName}} API.
/// Implements resilience patterns: retry logic, circuit breaker, timeout handling.
class {{ServiceName}}ApiClient {
  final String baseUrl;
  final Duration timeout;
  final int maxRetries;
  final String? apiKey;
  final http.Client _httpClient;
  final CircuitBreaker _circuitBreaker;

  {{ServiceName}}ApiClient({
    required this.baseUrl,
    this.timeout = const Duration(seconds: 5),
    this.maxRetries = 3,
    this.apiKey,
  })  : _httpClient = http.Client(),
        _circuitBreaker = CircuitBreaker(
          failureThreshold: 5,
          recoveryTimeout: const Duration(seconds: 30),
        );

  /// Close the HTTP client
  void close() {
    _httpClient.close();
  }

  /// Execute GET request
  Future<Map<String, dynamic>> get(
    String path, {
    Map<String, String>? queryParameters,
  }) async {
    final uri = _buildUri(path, queryParameters);
    return _request('GET', uri);
  }

  /// Execute POST request
  Future<Map<String, dynamic>> post(
    String path,
    Map<String, dynamic> data,
  ) async {
    final uri = _buildUri(path);
    return _request('POST', uri, body: data);
  }

  /// Execute PUT request
  Future<Map<String, dynamic>> put(
    String path,
    Map<String, dynamic> data,
  ) async {
    final uri = _buildUri(path);
    return _request('PUT', uri, body: data);
  }

  /// Execute PATCH request
  Future<Map<String, dynamic>> patch(
    String path,
    Map<String, dynamic> data,
  ) async {
    final uri = _buildUri(path);
    return _request('PATCH', uri, body: data);
  }

  /// Execute DELETE request
  Future<Map<String, dynamic>?> delete(String path) async {
    final uri = _buildUri(path);
    return _request('DELETE', uri);
  }

  /// Execute HTTP request with resilience patterns
  Future<Map<String, dynamic>?> _request(
    String method,
    Uri uri, {
    Map<String, dynamic>? body,
  }) async {
    // Check circuit breaker
    if (_circuitBreaker.isOpen) {
      throw CircuitBreakerOpenException('Circuit breaker is open');
    }

    int attempt = 0;
    Exception? lastException;

    while (attempt <= maxRetries) {
      try {
        final response = await _executeRequest(method, uri, body: body);
        _circuitBreaker.recordSuccess();
        return response;
      } on ApiClientException catch (e) {
        lastException = e;
        _circuitBreaker.recordFailure();

        // Don't retry on client errors (4xx)
        if (e.isClientError) {
          rethrow;
        }

        // Retry with exponential backoff
        if (attempt < maxRetries) {
          final delay = Duration(milliseconds: 100 * (1 << attempt));
          await Future.delayed(delay);
        }
      } catch (e) {
        lastException = e as Exception;
        _circuitBreaker.recordFailure();

        if (attempt < maxRetries) {
          final delay = Duration(milliseconds: 100 * (1 << attempt));
          await Future.delayed(delay);
        }
      }

      attempt++;
    }

    throw lastException ?? ApiClientException('Request failed', 0, null);
  }

  /// Execute single HTTP request
  Future<Map<String, dynamic>?> _executeRequest(
    String method,
    Uri uri, {
    Map<String, dynamic>? body,
  }) async {
    final headers = {
      'Content-Type': 'application/json',
      'Accept': 'application/json',
    };

    if (apiKey != null) {
      headers['Authorization'] = 'Bearer $apiKey';
    }

    http.Response response;

    try {
      switch (method) {
        case 'GET':
          response = await _httpClient
              .get(uri, headers: headers)
              .timeout(timeout);
          break;
        case 'POST':
          response = await _httpClient
              .post(
                uri,
                headers: headers,
                body: body != null ? jsonEncode(body) : null,
              )
              .timeout(timeout);
          break;
        case 'PUT':
          response = await _httpClient
              .put(
                uri,
                headers: headers,
                body: body != null ? jsonEncode(body) : null,
              )
              .timeout(timeout);
          break;
        case 'PATCH':
          response = await _httpClient
              .patch(
                uri,
                headers: headers,
                body: body != null ? jsonEncode(body) : null,
              )
              .timeout(timeout);
          break;
        case 'DELETE':
          response = await _httpClient
              .delete(uri, headers: headers)
              .timeout(timeout);
          break;
        default:
          throw ApiClientException('Invalid HTTP method: $method', 0, null);
      }
    } on TimeoutException {
      throw ApiClientException('Request timeout', 0, null);
    } catch (e) {
      throw ApiClientException('Network error: $e', 0, null);
    }

    if (response.statusCode < 200 || response.statusCode >= 300) {
      throw ApiClientException(
        'HTTP error: ${response.statusCode} - ${response.reasonPhrase}',
        response.statusCode,
        response.body,
      );
    }

    if (response.statusCode == 204 || response.body.isEmpty) {
      return null;
    }

    try {
      return jsonDecode(response.body) as Map<String, dynamic>;
    } catch (e) {
      throw ApiClientException(
        'Failed to parse JSON response: $e',
        response.statusCode,
        response.body,
      );
    }
  }

  /// Build URI from path and query parameters
  Uri _buildUri(String path, [Map<String, String>? queryParameters]) {
    final cleanPath = path.startsWith('/') ? path.substring(1) : path;
    final cleanBaseUrl = baseUrl.endsWith('/') ? baseUrl.substring(0, baseUrl.length - 1) : baseUrl;
    final url = '$cleanBaseUrl/$cleanPath';

    return Uri.parse(url).replace(queryParameters: queryParameters);
  }

  // Add domain-specific methods here
  // Example:
  // Future<Map<String, dynamic>> get{{Resource}}(String id) async {
  //   return await get('/{{resources}}/$id');
  // }
  //
  // Future<Map<String, dynamic>> create{{Resource}}(Map<String, dynamic> data) async {
  //   return await post('/{{resources}}', data);
  // }
  //
  // Future<Map<String, dynamic>> update{{Resource}}(String id, Map<String, dynamic> data) async {
  //   return await put('/{{resources}}/$id', data);
  // }
  //
  // Future<void> delete{{Resource}}(String id) async {
  //   await delete('/{{resources}}/$id');
  // }
}

/// Circuit breaker implementation
class CircuitBreaker {
  final int failureThreshold;
  final Duration recoveryTimeout;

  int _failureCount = 0;
  DateTime? _lastFailureTime;
  bool _isOpen = false;

  CircuitBreaker({
    required this.failureThreshold,
    required this.recoveryTimeout,
  });

  bool get isOpen {
    if (!_isOpen) {
      return false;
    }

    // Check if recovery timeout has passed
    if (_lastFailureTime != null) {
      final elapsed = DateTime.now().difference(_lastFailureTime!);
      if (elapsed >= recoveryTimeout) {
        // Try half-open state
        _isOpen = false;
        _failureCount = 0;
        return false;
      }
    }

    return true;
  }

  void recordSuccess() {
    _failureCount = 0;
    _isOpen = false;
    _lastFailureTime = null;
  }

  void recordFailure() {
    _failureCount++;
    _lastFailureTime = DateTime.now();

    if (_failureCount >= failureThreshold) {
      _isOpen = true;
      print('Circuit breaker opened');
    }
  }
}

/// Exception thrown when API client operations fail
class ApiClientException implements Exception {
  final String message;
  final int statusCode;
  final String? responseBody;

  ApiClientException(this.message, this.statusCode, this.responseBody);

  bool get isNetworkError => statusCode == 0;
  bool get isClientError => statusCode >= 400 && statusCode < 500;
  bool get isServerError => statusCode >= 500;

  @override
  String toString() => 'ApiClientException: $message';
}

/// Exception thrown when circuit breaker is open
class CircuitBreakerOpenException implements Exception {
  final String message;

  CircuitBreakerOpenException(this.message);

  @override
  String toString() => 'CircuitBreakerOpenException: $message';
}
