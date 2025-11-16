import 'package:flutter/material.dart';

/// Brand configuration for white-labeling
class BrandConfig {
  final String name;
  final Color primaryColor;
  final String? logoUrl;
  final String? fontFamily;
  final Map<String, dynamic>? customProperties;

  const BrandConfig({
    required this.name,
    required this.primaryColor,
    this.logoUrl,
    this.fontFamily,
    this.customProperties,
  });

  /// Default brand configuration
  static const defaultBrand = BrandConfig(
    name: 'Default Brand',
    primaryColor: Colors.blue,
    fontFamily: 'Roboto',
  );

  /// Create brand configuration from JSON
  factory BrandConfig.fromJson(Map<String, dynamic> json) {
    return BrandConfig(
      name: json['name'] as String,
      primaryColor: Color(json['primaryColor'] as int),
      logoUrl: json['logoUrl'] as String?,
      fontFamily: json['fontFamily'] as String?,
      customProperties: json['customProperties'] as Map<String, dynamic>?,
    );
  }

  /// Convert brand configuration to JSON
  Map<String, dynamic> toJson() {
    return {
      'name': name,
      'primaryColor': primaryColor.value,
      'logoUrl': logoUrl,
      'fontFamily': fontFamily,
      'customProperties': customProperties,
    };
  }

  /// Copy with modifications
  BrandConfig copyWith({
    String? name,
    Color? primaryColor,
    String? logoUrl,
    String? fontFamily,
    Map<String, dynamic>? customProperties,
  }) {
    return BrandConfig(
      name: name ?? this.name,
      primaryColor: primaryColor ?? this.primaryColor,
      logoUrl: logoUrl ?? this.logoUrl,
      fontFamily: fontFamily ?? this.fontFamily,
      customProperties: customProperties ?? this.customProperties,
    );
  }
}
