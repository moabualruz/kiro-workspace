import 'package:graphql_flutter/graphql_flutter.dart';
import 'package:logger/logger.dart';

/// GraphQL client wrapper
class GraphQLClientWrapper {
  final GraphQLClient _client;
  final Logger _logger;

  GraphQLClientWrapper({
    required String endpoint,
    required Logger logger,
    String? authToken,
    String? tenantId,
  })  : _logger = logger,
        _client = GraphQLClient(
          link: _createLink(
            endpoint: endpoint,
            authToken: authToken,
            tenantId: tenantId,
          ),
          cache: GraphQLCache(
            store: InMemoryStore(),
          ),
        );

  /// Create GraphQL link with auth and tenant headers
  static Link _createLink({
    required String endpoint,
    String? authToken,
    String? tenantId,
  }) {
    final httpLink = HttpLink(endpoint);

    if (authToken != null || tenantId != null) {
      final authLink = AuthLink(
        getToken: () async {
          final headers = <String, String>{};
          if (authToken != null) {
            headers['Authorization'] = 'Bearer $authToken';
          }
          if (tenantId != null) {
            headers['X-Tenant-ID'] = tenantId;
          }
          return headers.isNotEmpty ? headers.toString() : null;
        },
        headerKey: 'headers',
      );

      return authLink.concat(httpLink);
    }

    return httpLink;
  }

  /// Execute a query
  Future<QueryResult> query(
    String query, {
    Map<String, dynamic>? variables,
    FetchPolicy? fetchPolicy,
  }) async {
    try {
      final options = QueryOptions(
        document: gql(query),
        variables: variables ?? {},
        fetchPolicy: fetchPolicy ?? FetchPolicy.networkOnly,
      );

      final result = await _client.query(options);

      if (result.hasException) {
        _logger.e('GraphQL Query Error: ${result.exception}');
      }

      return result;
    } catch (e) {
      _logger.e('GraphQL Query Exception: $e');
      rethrow;
    }
  }

  /// Execute a mutation
  Future<QueryResult> mutate(
    String mutation, {
    Map<String, dynamic>? variables,
  }) async {
    try {
      final options = MutationOptions(
        document: gql(mutation),
        variables: variables ?? {},
      );

      final result = await _client.mutate(options);

      if (result.hasException) {
        _logger.e('GraphQL Mutation Error: ${result.exception}');
      }

      return result;
    } catch (e) {
      _logger.e('GraphQL Mutation Exception: $e');
      rethrow;
    }
  }

  /// Subscribe to a GraphQL subscription
  Stream<QueryResult> subscribe(
    String subscription, {
    Map<String, dynamic>? variables,
  }) {
    try {
      final options = SubscriptionOptions(
        document: gql(subscription),
        variables: variables ?? {},
      );

      return _client.subscribe(options);
    } catch (e) {
      _logger.e('GraphQL Subscription Exception: $e');
      rethrow;
    }
  }

  /// Get the underlying GraphQL client
  GraphQLClient get client => _client;
}
