import 'dart:async';
import 'dart:convert';
import 'package:shelf/shelf.dart';
import 'package:shelf_router/shelf_router.dart';

// Serverpod alternative imports
// import 'package:serverpod/serverpod.dart';

import '../../application/use_cases/create_{{entity_name}}_use_case.dart';
import '../../application/use_cases/get_{{entity_name}}_use_case.dart';
import '../../application/use_cases/update_{{entity_name}}_use_case.dart';
import '../../application/use_cases/delete_{{entity_name}}_use_case.dart';
import '../../application/use_cases/list_{{entity_name}}s_use_case.dart';
import '../../application/commands/create_{{entity_name}}_command.dart';
import '../../application/commands/update_{{entity_name}}_command.dart';
import '../../application/commands/delete_{{entity_name}}_command.dart';
import '../../application/queries/get_{{entity_name}}_query.dart';
import '../../application/queries/list_{{entity_name}}s_query.dart';
import 'dto/create_{{entity_name}}_request.dart';
import 'dto/update_{{entity_name}}_request.dart';
import 'dto/{{entity_name}}_response.dart';
import '../../domain/exceptions/validation_exception.dart';
import '../../domain/exceptions/not_found_exception.dart';

/// REST Controller for {{EntityName}} operations.
///
/// This controller is a primary adapter in hexagonal architecture.
/// It handles HTTP requests/responses and delegates business logic to use cases.
///
/// Responsibilities:
/// - Route HTTP requests to appropriate handlers
/// - Validate incoming requests
/// - Invoke application layer use cases
/// - Map domain results to HTTP responses
/// - Handle errors and return appropriate status codes
class {{EntityName}}Controller {
  final Create{{EntityName}}UseCase _create{{EntityName}}UseCase;
  final Get{{EntityName}}UseCase _get{{EntityName}}UseCase;
  final Update{{EntityName}}UseCase _update{{EntityName}}UseCase;
  final Delete{{EntityName}}UseCase _delete{{EntityName}}UseCase;
  final List{{EntityName}}sUseCase _list{{EntityName}}sUseCase;

  {{EntityName}}Controller({
    required Create{{EntityName}}UseCase create{{EntityName}}UseCase,
    required Get{{EntityName}}UseCase get{{EntityName}}UseCase,
    required Update{{EntityName}}UseCase update{{EntityName}}UseCase,
    required Delete{{EntityName}}UseCase delete{{EntityName}}UseCase,
    required List{{EntityName}}sUseCase list{{EntityName}}sUseCase,
  })  : _create{{EntityName}}UseCase = create{{EntityName}}UseCase,
        _get{{EntityName}}UseCase = get{{EntityName}}UseCase,
        _update{{EntityName}}UseCase = update{{EntityName}}UseCase,
        _delete{{EntityName}}UseCase = delete{{EntityName}}UseCase,
        _list{{EntityName}}sUseCase = list{{EntityName}}sUseCase;

  /// Configure routes for {{entityName}} operations
  Router get router {
    final router = Router();

    router.post('/api/v1/{{entity-name}}s', _create{{EntityName}});
    router.get('/api/v1/{{entity-name}}s/<id>', _get{{EntityName}});
    router.get('/api/v1/{{entity-name}}s', _list{{EntityName}}s);
    router.put('/api/v1/{{entity-name}}s/<id>', _update{{EntityName}});
    router.delete('/api/v1/{{entity-name}}s/<id>', _delete{{EntityName}});

    return router;
  }

  /// Create a new {{entityName}}.
  ///
  /// Returns HTTP 201 with the created {{entityName}} on success.
  /// Returns HTTP 400 for validation errors.
  /// Returns HTTP 500 for internal errors.
  Future<Response> _create{{EntityName}}(Request request) async {
    try {
      final body = await request.readAsString();
      final json = jsonDecode(body) as Map<String, dynamic>;
      final requestDto = Create{{EntityName}}Request.fromJson(json);

      final command = Create{{EntityName}}Command(
        title: requestDto.title,
        description: requestDto.description,
        // Add other fields as needed
      );

      final {{entityName}} = await _create{{EntityName}}UseCase.execute(command);
      final response = {{EntityName}}Response.fromDomain({{entityName}});

      return Response(
        201,
        body: jsonEncode(response.toJson()),
        headers: {'Content-Type': 'application/json'},
      );
    } on ValidationException catch (e) {
      return Response(
        400,
        body: jsonEncode({'error': e.message}),
        headers: {'Content-Type': 'application/json'},
      );
    } catch (e) {
      return Response(
        500,
        body: jsonEncode({'error': 'Failed to create {{entityName}}: ${e.toString()}'}),
        headers: {'Content-Type': 'application/json'},
      );
    }
  }

  /// Get a {{entityName}} by ID.
  ///
  /// Returns HTTP 200 with the {{entityName}} on success.
  /// Returns HTTP 404 if {{entityName}} not found.
  /// Returns HTTP 500 for internal errors.
  Future<Response> _get{{EntityName}}(Request request, String id) async {
    try {
      final query = Get{{EntityName}}Query(id: id);
      final {{entityName}} = await _get{{EntityName}}UseCase.execute(query);
      final response = {{EntityName}}Response.fromDomain({{entityName}});

      return Response.ok(
        jsonEncode(response.toJson()),
        headers: {'Content-Type': 'application/json'},
      );
    } on NotFoundException catch (e) {
      return Response.notFound(
        jsonEncode({'error': '{{EntityName}} with id $id not found'}),
        headers: {'Content-Type': 'application/json'},
      );
    } catch (e) {
      return Response.internalServerError(
        body: jsonEncode({'error': 'Failed to retrieve {{entityName}}: ${e.toString()}'}),
        headers: {'Content-Type': 'application/json'},
      );
    }
  }

  /// List all {{entityName}}s with optional pagination.
  ///
  /// Query parameters:
  /// - page: Page number (default: 1)
  /// - limit: Items per page (default: 10)
  ///
  /// Returns HTTP 200 with list of {{entityName}}s on success.
  /// Returns HTTP 500 for internal errors.
  Future<Response> _list{{EntityName}}s(Request request) async {
    try {
      final params = request.url.queryParameters;
      final page = int.tryParse(params['page'] ?? '1') ?? 1;
      final limit = int.tryParse(params['limit'] ?? '10') ?? 10;

      final query = List{{EntityName}}sQuery(page: page, limit: limit);
      final {{entityName}}s = await _list{{EntityName}}sUseCase.execute(query);
      final responses = {{entityName}}s
          .map(({{entityName}}) => {{EntityName}}Response.fromDomain({{entityName}}))
          .toList();

      return Response.ok(
        jsonEncode(responses.map((r) => r.toJson()).toList()),
        headers: {'Content-Type': 'application/json'},
      );
    } catch (e) {
      return Response.internalServerError(
        body: jsonEncode({'error': 'Failed to list {{entityName}}s: ${e.toString()}'}),
        headers: {'Content-Type': 'application/json'},
      );
    }
  }

  /// Update an existing {{entityName}}.
  ///
  /// Returns HTTP 200 with the updated {{entityName}} on success.
  /// Returns HTTP 400 for validation errors.
  /// Returns HTTP 404 if {{entityName}} not found.
  /// Returns HTTP 500 for internal errors.
  Future<Response> _update{{EntityName}}(Request request, String id) async {
    try {
      final body = await request.readAsString();
      final json = jsonDecode(body) as Map<String, dynamic>;
      final requestDto = Update{{EntityName}}Request.fromJson(json);

      final command = Update{{EntityName}}Command(
        id: id,
        title: requestDto.title,
        description: requestDto.description,
        // Add other fields as needed
      );

      final {{entityName}} = await _update{{EntityName}}UseCase.execute(command);
      final response = {{EntityName}}Response.fromDomain({{entityName}});

      return Response.ok(
        jsonEncode(response.toJson()),
        headers: {'Content-Type': 'application/json'},
      );
    } on NotFoundException catch (e) {
      return Response.notFound(
        jsonEncode({'error': '{{EntityName}} with id $id not found'}),
        headers: {'Content-Type': 'application/json'},
      );
    } on ValidationException catch (e) {
      return Response(
        400,
        body: jsonEncode({'error': e.message}),
        headers: {'Content-Type': 'application/json'},
      );
    } catch (e) {
      return Response.internalServerError(
        body: jsonEncode({'error': 'Failed to update {{entityName}}: ${e.toString()}'}),
        headers: {'Content-Type': 'application/json'},
      );
    }
  }

  /// Delete a {{entityName}}.
  ///
  /// Returns HTTP 204 on success.
  /// Returns HTTP 404 if {{entityName}} not found.
  /// Returns HTTP 500 for internal errors.
  Future<Response> _delete{{EntityName}}(Request request, String id) async {
    try {
      final command = Delete{{EntityName}}Command(id: id);
      await _delete{{EntityName}}UseCase.execute(command);

      return Response(
        204,
        headers: {'Content-Type': 'application/json'},
      );
    } on NotFoundException catch (e) {
      return Response.notFound(
        jsonEncode({'error': '{{EntityName}} with id $id not found'}),
        headers: {'Content-Type': 'application/json'},
      );
    } catch (e) {
      return Response.internalServerError(
        body: jsonEncode({'error': 'Failed to delete {{entityName}}: ${e.toString()}'}),
        headers: {'Content-Type': 'application/json'},
      );
    }
  }
}

// ============================================================================
// Serverpod Alternative Implementation
// ============================================================================

/*
import 'package:serverpod/serverpod.dart';

class {{EntityName}}Endpoint extends Endpoint {
  final Create{{EntityName}}UseCase _create{{EntityName}}UseCase;
  final Get{{EntityName}}UseCase _get{{EntityName}}UseCase;
  final Update{{EntityName}}UseCase _update{{EntityName}}UseCase;
  final Delete{{EntityName}}UseCase _delete{{EntityName}}UseCase;
  final List{{EntityName}}sUseCase _list{{EntityName}}sUseCase;

  {{EntityName}}Endpoint({
    required Create{{EntityName}}UseCase create{{EntityName}}UseCase,
    required Get{{EntityName}}UseCase get{{EntityName}}UseCase,
    required Update{{EntityName}}UseCase update{{EntityName}}UseCase,
    required Delete{{EntityName}}UseCase delete{{EntityName}}UseCase,
    required List{{EntityName}}sUseCase list{{EntityName}}sUseCase,
  })  : _create{{EntityName}}UseCase = create{{EntityName}}UseCase,
        _get{{EntityName}}UseCase = get{{EntityName}}UseCase,
        _update{{EntityName}}UseCase = update{{EntityName}}UseCase,
        _delete{{EntityName}}UseCase = delete{{EntityName}}UseCase,
        _list{{EntityName}}sUseCase = list{{EntityName}}sUseCase;

  Future<{{EntityName}}Response> create{{EntityName}}(
    Session session,
    Create{{EntityName}}Request request,
  ) async {
    try {
      final command = Create{{EntityName}}Command(
        title: request.title,
        description: request.description,
      );

      final {{entityName}} = await _create{{EntityName}}UseCase.execute(command);
      return {{EntityName}}Response.fromDomain({{entityName}});
    } on ValidationException catch (e) {
      throw BadRequestException(e.message);
    } catch (e) {
      throw InternalServerException('Failed to create {{entityName}}: ${e.toString()}');
    }
  }

  Future<{{EntityName}}Response> get{{EntityName}}(
    Session session,
    String id,
  ) async {
    try {
      final query = Get{{EntityName}}Query(id: id);
      final {{entityName}} = await _get{{EntityName}}UseCase.execute(query);
      return {{EntityName}}Response.fromDomain({{entityName}});
    } on NotFoundException catch (e) {
      throw NotFoundException('{{EntityName}} with id $id not found');
    } catch (e) {
      throw InternalServerException('Failed to retrieve {{entityName}}: ${e.toString()}');
    }
  }

  Future<List<{{EntityName}}Response>> list{{EntityName}}s(
    Session session, {
    int page = 1,
    int limit = 10,
  }) async {
    try {
      final query = List{{EntityName}}sQuery(page: page, limit: limit);
      final {{entityName}}s = await _list{{EntityName}}sUseCase.execute(query);
      return {{entityName}}s
          .map(({{entityName}}) => {{EntityName}}Response.fromDomain({{entityName}}))
          .toList();
    } catch (e) {
      throw InternalServerException('Failed to list {{entityName}}s: ${e.toString()}');
    }
  }

  Future<{{EntityName}}Response> update{{EntityName}}(
    Session session,
    String id,
    Update{{EntityName}}Request request,
  ) async {
    try {
      final command = Update{{EntityName}}Command(
        id: id,
        title: request.title,
        description: request.description,
      );

      final {{entityName}} = await _update{{EntityName}}UseCase.execute(command);
      return {{EntityName}}Response.fromDomain({{entityName}});
    } on NotFoundException catch (e) {
      throw NotFoundException('{{EntityName}} with id $id not found');
    } on ValidationException catch (e) {
      throw BadRequestException(e.message);
    } catch (e) {
      throw InternalServerException('Failed to update {{entityName}}: ${e.toString()}');
    }
  }

  Future<void> delete{{EntityName}}(
    Session session,
    String id,
  ) async {
    try {
      final command = Delete{{EntityName}}Command(id: id);
      await _delete{{EntityName}}UseCase.execute(command);
    } on NotFoundException catch (e) {
      throw NotFoundException('{{EntityName}} with id $id not found');
    } catch (e) {
      throw InternalServerException('Failed to delete {{entityName}}: ${e.toString()}');
    }
  }
}
*/
