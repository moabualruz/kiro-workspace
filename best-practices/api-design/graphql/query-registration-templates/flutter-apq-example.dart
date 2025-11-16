/**
 * Flutter GraphQL with Automatic Persisted Queries (APQ)
 * 
 * This example demonstrates how to implement APQ in a Flutter application
 * using the graphql package with custom link implementation.
 */

import 'package:graphql/client.dart';
import 'package:crypto/crypto.dart';
import 'dart:convert';

/// APQ Configuration
class APQConfig {
  final String endpoint;
  final Duration cacheTTL;
  final bool useGETForHashedQueries;
  
  const APQConfig({
    required this.endpoint,
    this.cacheTTL = const Duration(hours: 24),
    this.useGETForHashedQueries = true,
  });
}

/// Persisted Query Entry
class PersistedQueryEntry {
  final String hash;
  final String query;
  final String operationName;
  final DateTime registeredAt;
  
  PersistedQueryEntry({
    required this.hash,
    required this.query,
    required this.operationName,
    DateTime? registeredAt,
  }) : registeredAt = registeredAt ?? DateTime.now();
  
  Map<String, dynamic> toJson() => {
    'hash': hash,
    'query': query,
    'operationName': operationName,
    'registeredAt': registeredAt.toIso8601String(),
  };
}

/// APQ Cache interface
abstract class APQCache {
  Future<String?> getQuery(String hash);
  Future<void> cacheQuery(String hash, String query, String operationName);
  Future<void> clear();
}

/// In-memory APQ cache implementation
class InMemoryAPQCache implements APQCache {
  final Map<String, PersistedQueryEntry> _cache = {};
  final Duration ttl;
  
  InMemoryAPQCache({this.ttl = const Duration(hours: 24)});
  
  @override
  Future<String?> getQuery(String hash) async {
    final entry = _cache[hash];
    
    if (entry == null) {
      return null;
    }
    
    // Check if entry has expired
    if (DateTime.now().difference(entry.registeredAt) > ttl) {
      _cache.remove(hash);
      return null;
    }
    
    return entry.query;
  }
  
  @override
  Future<void> cacheQuery(
    String hash,
    String query,
    String operationName,
  ) async {
    _cache[hash] = PersistedQueryEntry(
      hash: hash,
      query: query,
      operationName: operationName,
    );
  }
  
  @override
  Future<void> clear() async {
    _cache.clear();
  }
}

/// Hive-based APQ cache for persistent storage
class HiveAPQCache implements APQCache {
  final String boxName = 'graphql_apq_cache';
  final Duration ttl;
  
  HiveAPQCache({this.ttl = const Duration(hours: 24)});
  
  @override
  Future<String?> getQuery(String hash) async {
    // Implementation would use Hive package
    // final box = await Hive.openBox<PersistedQueryEntry>(boxName);
    // final entry = box.get(hash);
    // if (entry != null && DateTime.now().difference(entry.registeredAt) < ttl) {
    //   return entry.query;
    // }
    // return null;
    return null;
  }
  
  @override
  Future<void> cacheQuery(
    String hash,
    String query,
    String operationName,
  ) async {
    // Implementation would use Hive package
    // final box = await Hive.openBox<PersistedQueryEntry>(boxName);
    // box.put(hash, PersistedQueryEntry(
    //   hash: hash,
    //   query: query,
    //   operationName: operationName,
    // ));
  }
  
  @override
  Future<void> clear() async {
    // Implementation would use Hive package
    // final box = await Hive.openBox<PersistedQueryEntry>(boxName);
    // await box.clear();
  }
}

/// APQ Link for GraphQL client
class APQLink extends Link {
  final APQCache cache;
  final Link nextLink;
  final APQConfig config;
  
  APQLink({
    required this.cache,
    required this.nextLink,
    required this.config,
  });
  
  @override
  Stream<Response> request(
    Request request, [
    NextLink? forward,
  ]) async* {
    // Calculate SHA-256 hash of query
    final queryString = request.operation.document.toString();
    final hash = _calculateSHA256(queryString);
    
    // Check if query is already cached
    final cachedQuery = await cache.getQuery(hash);
    
    if (cachedQuery != null) {
      // Query is cached, send only hash
      yield* _executeWithHash(request, hash, forward);
    } else {
      // Query not cached, send full query with hash
      yield* _executeWithQueryAndHash(request, hash, queryString, forward);
    }
  }
  
  Stream<Response> _executeWithHash(
    Request request,
    String hash,
    NextLink? forward,
  ) async* {
    // Create request with only hash
    final modifiedRequest = _createAPQRequest(
      request,
      hash: hash,
      query: null,
    );
    
    try {
      yield* (forward ?? nextLink).request(modifiedRequest);
    } on OperationException catch (e) {
      // Check if error is PersistedQueryNotFound
      if (_isPersistedQueryNotFound(e)) {
        // Retry with full query
        final queryString = request.operation.document.toString();
        final retryRequest = _createAPQRequest(
          request,
          hash: hash,
          query: queryString,
        );
        
        yield* (forward ?? nextLink).request(retryRequest);
      } else {
        rethrow;
      }
    }
  }
  
  Stream<Response> _executeWithQueryAndHash(
    Request request,
    String hash,
    String queryString,
    NextLink? forward,
  ) async* {
    // Create request with both query and hash
    final modifiedRequest = _createAPQRequest(
      request,
      hash: hash,
      query: queryString,
    );
    
    yield* (forward ?? nextLink).request(modifiedRequest);
    
    // Cache the query after successful execution
    final operationName = request.operation.operationName;
    if (operationName != null) {
      await cache.cacheQuery(hash, queryString, operationName);
    }
  }
  
  Request _createAPQRequest(
    Request request, {
    required String hash,
    required String? query,
  }) {
    final extensions = {
      'persistedQuery': {
        'version': 1,
        'sha256Hash': hash,
      },
    };
    
    // Create new request with APQ extensions
    return Request(
      operation: request.operation,
      context: request.context,
    )..context.setEntry(
      ContextEntry(
        key: 'persistedQuery',
        value: extensions,
      ),
    );
  }
  
  bool _isPersistedQueryNotFound(OperationException e) {
    if (e.graphqlErrors.isEmpty) {
      return false;
    }
    
    final error = e.graphqlErrors.first;
    final extensions = error.extensions;
    
    return extensions?['classification'] == 'PersistedQueryNotFound';
  }
  
  String _calculateSHA256(String input) {
    return sha256.convert(utf8.encode(input)).toString();
  }
}

/// GraphQL client factory with APQ support
class APQGraphQLClientFactory {
  static GraphQLClient createClient({
    required APQConfig config,
    APQCache? cache,
  }) {
    final apqCache = cache ?? InMemoryAPQCache();
    
    final httpLink = HttpLink(config.endpoint);
    
    final apqLink = APQLink(
      cache: apqCache,
      nextLink: httpLink,
      config: config,
    );
    
    return GraphQLClient(
      cache: GraphQLCache(),
      link: apqLink,
    );
  }
}

/// Usage example
void main() async {
  // Create APQ configuration
  final config = APQConfig(
    endpoint: 'http://localhost:4000/graphql',
    useGETForHashedQueries: true,
  );
  
  // Create GraphQL client with APQ
  final client = APQGraphQLClientFactory.createClient(
    config: config,
    cache: InMemoryAPQCache(),
  );
  
  // Example query
  const query = '''
    query GetUser(\$id: ID!) {
      user(id: \$id) {
        id
        name
        email
      }
    }
  ''';
  
  // Execute query
  final result = await client.query(
    QueryOptions(
      document: gql(query),
      variables: {'id': 'user-123'},
    ),
  );
  
  if (result.hasException) {
    print('Error: ${result.exception}');
  } else {
    print('Data: ${result.data}');
  }
}

/// Advanced: APQ with metrics
class APQMetricsLink extends Link {
  final Link nextLink;
  final APQMetrics metrics;
  
  APQMetricsLink({
    required this.nextLink,
    required this.metrics,
  });
  
  @override
  Stream<Response> request(
    Request request, [
    NextLink? forward,
  ]) async* {
    final startTime = DateTime.now();
    
    yield* (forward ?? nextLink).request(request).map((response) {
      final duration = DateTime.now().difference(startTime);
      metrics.recordQueryExecution(duration.inMilliseconds);
      
      if (response.hasException) {
        metrics.recordError(response.exception.toString());
      }
      
      return response;
    });
  }
}

/// Metrics collection
class APQMetrics {
  int _cacheHits = 0;
  int _cacheMisses = 0;
  int _errors = 0;
  final List<int> _executionTimes = [];
  
  int get cacheHits => _cacheHits;
  int get cacheMisses => _cacheMisses;
  int get errors => _errors;
  
  double get cacheHitRate {
    final total = _cacheHits + _cacheMisses;
    return total == 0 ? 0 : _cacheHits / total;
  }
  
  double get averageExecutionTime {
    return _executionTimes.isEmpty
        ? 0
        : _executionTimes.reduce((a, b) => a + b) / _executionTimes.length;
  }
  
  void recordCacheHit() => _cacheHits++;
  void recordCacheMiss() => _cacheMisses++;
  void recordError(String error) => _errors++;
  void recordQueryExecution(int duration) => _executionTimes.add(duration);
  
  void reset() {
    _cacheHits = 0;
    _cacheMisses = 0;
    _errors = 0;
    _executionTimes.clear();
  }
  
  Map<String, dynamic> toJson() => {
    'cacheHits': _cacheHits,
    'cacheMisses': _cacheMisses,
    'cacheHitRate': cacheHitRate,
    'errors': _errors,
    'averageExecutionTime': averageExecutionTime,
  };
}

/// Application configuration
class GraphQLAppConfig {
  static late GraphQLClient _client;
  static late APQMetrics _metrics;
  
  static Future<void> initialize() async {
    _metrics = APQMetrics();
    
    final config = APQConfig(
      endpoint: 'http://localhost:4000/graphql',
    );
    
    _client = APQGraphQLClientFactory.createClient(
      config: config,
      cache: InMemoryAPQCache(),
    );
  }
  
  static GraphQLClient get client => _client;
  static APQMetrics get metrics => _metrics;
}
