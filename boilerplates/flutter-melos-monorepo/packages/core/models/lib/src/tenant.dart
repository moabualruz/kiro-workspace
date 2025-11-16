import 'package:json_annotation/json_annotation.dart';

part 'tenant.g.dart';

/// Tenant model for multi-tenancy
@JsonSerializable()
class Tenant {
  final String id;
  final String name;
  final String? logoUrl;
  final Map<String, dynamic>? settings;
  final DateTime createdAt;
  final DateTime updatedAt;

  const Tenant({
    required this.id,
    required this.name,
    this.logoUrl,
    this.settings,
    required this.createdAt,
    required this.updatedAt,
  });

  factory Tenant.fromJson(Map<String, dynamic> json) => _$TenantFromJson(json);
  Map<String, dynamic> toJson() => _$TenantToJson(this);
}
