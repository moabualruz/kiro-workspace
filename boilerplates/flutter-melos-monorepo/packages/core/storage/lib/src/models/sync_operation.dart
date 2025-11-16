/// Sync operation model
class SyncOperationModel {
  final String operation; // 'create', 'update', 'delete'
  final String entityType;
  final String entityId;
  final String? data;
  final DateTime createdAt;

  SyncOperationModel({
    required this.operation,
    required this.entityType,
    required this.entityId,
    this.data,
    DateTime? createdAt,
  }) : createdAt = createdAt ?? DateTime.now();

  factory SyncOperationModel.create({
    required String entityType,
    required String entityId,
    required String data,
  }) {
    return SyncOperationModel(
      operation: 'create',
      entityType: entityType,
      entityId: entityId,
      data: data,
    );
  }

  factory SyncOperationModel.update({
    required String entityType,
    required String entityId,
    required String data,
  }) {
    return SyncOperationModel(
      operation: 'update',
      entityType: entityType,
      entityId: entityId,
      data: data,
    );
  }

  factory SyncOperationModel.delete({
    required String entityType,
    required String entityId,
  }) {
    return SyncOperationModel(
      operation: 'delete',
      entityType: entityType,
      entityId: entityId,
    );
  }
}
