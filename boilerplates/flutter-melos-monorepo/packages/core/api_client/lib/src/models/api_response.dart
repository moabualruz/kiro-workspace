import 'api_error.dart';

/// Generic API response wrapper
class ApiResponse<T> {
  final T? data;
  final ApiError? error;
  final int? statusCode;

  const ApiResponse._({
    this.data,
    this.error,
    this.statusCode,
  });

  /// Create a successful response
  factory ApiResponse.success({
    required T data,
    int? statusCode,
  }) {
    return ApiResponse._(
      data: data,
      statusCode: statusCode,
    );
  }

  /// Create an error response
  factory ApiResponse.error({
    required ApiError error,
  }) {
    return ApiResponse._(
      error: error,
      statusCode: error.statusCode,
    );
  }

  /// Check if the response is successful
  bool get isSuccess => error == null && data != null;

  /// Check if the response is an error
  bool get isError => error != null;

  /// Fold the response into a single value
  R fold<R>({
    required R Function(T data) onSuccess,
    required R Function(ApiError error) onError,
  }) {
    if (isSuccess) {
      return onSuccess(data as T);
    } else {
      return onError(error!);
    }
  }
}
