import 'package:dio/dio.dart';

/// Interceptor to add tenant ID to requests
class TenantInterceptor extends Interceptor {
  final String tenantId;

  TenantInterceptor({required this.tenantId});

  @override
  void onRequest(RequestOptions options, RequestInterceptorHandler handler) {
    options.headers['X-Tenant-ID'] = tenantId;
    super.onRequest(options, handler);
  }
}
