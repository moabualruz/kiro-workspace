import 'package:dio/dio.dart';
import 'package:logger/logger.dart';
import '../interceptors/auth_interceptor.dart';
import '../interceptors/logging_interceptor.dart';
import '../interceptors/tenant_interceptor.dart';
import '../models/api_response.dart';
import '../models/api_error.dart';

/// REST API client using Dio
class RestClient {
  final Dio _dio;
  final Logger _logger;

  RestClient({
    required String baseUrl,
    required Logger logger,
    String? authToken,
    String? tenantId,
    Duration? connectTimeout,
    Duration? receiveTimeout,
  })  : _logger = logger,
        _dio = Dio(
          BaseOptions(
            baseUrl: baseUrl,
            connectTimeout: connectTimeout ?? const Duration(seconds: 30),
            receiveTimeout: receiveTimeout ?? const Duration(seconds: 30),
            headers: {
              'Content-Type': 'application/json',
              'Accept': 'application/json',
            },
          ),
        ) {
    // Add interceptors
    _dio.interceptors.addAll([
      LoggingInterceptor(logger: _logger),
      if (authToken != null) AuthInterceptor(authToken: authToken),
      if (tenantId != null) TenantInterceptor(tenantId: tenantId),
    ]);
  }

  /// GET request
  Future<ApiResponse<T>> get<T>(
    String path, {
    Map<String, dynamic>? queryParameters,
    Options? options,
    T Function(dynamic)? fromJson,
  }) async {
    try {
      final response = await _dio.get(
        path,
        queryParameters: queryParameters,
        options: options,
      );

      return ApiResponse<T>.success(
        data: fromJson != null ? fromJson(response.data) : response.data as T,
        statusCode: response.statusCode,
      );
    } on DioException catch (e) {
      return _handleError<T>(e);
    } catch (e) {
      return ApiResponse<T>.error(
        error: ApiError(
          message: e.toString(),
          statusCode: 500,
        ),
      );
    }
  }

  /// POST request
  Future<ApiResponse<T>> post<T>(
    String path, {
    dynamic data,
    Map<String, dynamic>? queryParameters,
    Options? options,
    T Function(dynamic)? fromJson,
  }) async {
    try {
      final response = await _dio.post(
        path,
        data: data,
        queryParameters: queryParameters,
        options: options,
      );

      return ApiResponse<T>.success(
        data: fromJson != null ? fromJson(response.data) : response.data as T,
        statusCode: response.statusCode,
      );
    } on DioException catch (e) {
      return _handleError<T>(e);
    } catch (e) {
      return ApiResponse<T>.error(
        error: ApiError(
          message: e.toString(),
          statusCode: 500,
        ),
      );
    }
  }

  /// PUT request
  Future<ApiResponse<T>> put<T>(
    String path, {
    dynamic data,
    Map<String, dynamic>? queryParameters,
    Options? options,
    T Function(dynamic)? fromJson,
  }) async {
    try {
      final response = await _dio.put(
        path,
        data: data,
        queryParameters: queryParameters,
        options: options,
      );

      return ApiResponse<T>.success(
        data: fromJson != null ? fromJson(response.data) : response.data as T,
        statusCode: response.statusCode,
      );
    } on DioException catch (e) {
      return _handleError<T>(e);
    } catch (e) {
      return ApiResponse<T>.error(
        error: ApiError(
          message: e.toString(),
          statusCode: 500,
        ),
      );
    }
  }

  /// PATCH request
  Future<ApiResponse<T>> patch<T>(
    String path, {
    dynamic data,
    Map<String, dynamic>? queryParameters,
    Options? options,
    T Function(dynamic)? fromJson,
  }) async {
    try {
      final response = await _dio.patch(
        path,
        data: data,
        queryParameters: queryParameters,
        options: options,
      );

      return ApiResponse<T>.success(
        data: fromJson != null ? fromJson(response.data) : response.data as T,
        statusCode: response.statusCode,
      );
    } on DioException catch (e) {
      return _handleError<T>(e);
    } catch (e) {
      return ApiResponse<T>.error(
        error: ApiError(
          message: e.toString(),
          statusCode: 500,
        ),
      );
    }
  }

  /// DELETE request
  Future<ApiResponse<T>> delete<T>(
    String path, {
    dynamic data,
    Map<String, dynamic>? queryParameters,
    Options? options,
    T Function(dynamic)? fromJson,
  }) async {
    try {
      final response = await _dio.delete(
        path,
        data: data,
        queryParameters: queryParameters,
        options: options,
      );

      return ApiResponse<T>.success(
        data: fromJson != null ? fromJson(response.data) : response.data as T,
        statusCode: response.statusCode,
      );
    } on DioException catch (e) {
      return _handleError<T>(e);
    } catch (e) {
      return ApiResponse<T>.error(
        error: ApiError(
          message: e.toString(),
          statusCode: 500,
        ),
      );
    }
  }

  /// Handle Dio errors
  ApiResponse<T> _handleError<T>(DioException error) {
    _logger.e('API Error: ${error.message}', error: error);

    return ApiResponse<T>.error(
      error: ApiError(
        message: error.response?.data?['message'] ?? error.message ?? 'Unknown error',
        statusCode: error.response?.statusCode ?? 500,
        errors: error.response?.data?['errors'],
      ),
    );
  }

  /// Update auth token
  void updateAuthToken(String token) {
    _dio.interceptors.removeWhere((i) => i is AuthInterceptor);
    _dio.interceptors.add(AuthInterceptor(authToken: token));
  }

  /// Update tenant ID
  void updateTenantId(String tenantId) {
    _dio.interceptors.removeWhere((i) => i is TenantInterceptor);
    _dio.interceptors.add(TenantInterceptor(tenantId: tenantId));
  }

  /// Clear auth token
  void clearAuthToken() {
    _dio.interceptors.removeWhere((i) => i is AuthInterceptor);
  }
}
