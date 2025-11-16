/// API error model
class ApiError {
  final String message;
  final int statusCode;
  final Map<String, dynamic>? errors;

  const ApiError({
    required this.message,
    required this.statusCode,
    this.errors,
  });

  @override
  String toString() {
    return 'ApiError(message: $message, statusCode: $statusCode, errors: $errors)';
  }
}
