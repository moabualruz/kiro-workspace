/// User information model
class UserInfo {
  final String id;
  final String email;
  final String name;
  final String? avatarUrl;
  final Map<String, dynamic>? metadata;

  const UserInfo({
    required this.id,
    required this.email,
    required this.name,
    this.avatarUrl,
    this.metadata,
  });
}
