import { Product } from '../../../domain/model/entity/product';
import { ProductId } from '../../../domain/model/value-object/product-id';
import { ProductName } from '../../../domain/model/value-object/product-name';
import { Money } from '../../../domain/model/value-object/money';
import { SKU } from '../../../domain/model/value-object/sku';
import { ProductEntity } from '../entity/product.entity';

/**
 * Mapper between domain Product and TypeORM ProductEntity.
 * Handles conversion at the persistence boundary.
 */
export class ProductMapper {
  /**
   * Convert domain Product to TypeORM entity.
   */
  static toEntity(product: Product): ProductEntity {
    const entity = new ProductEntity();
    entity.id = product.id.value;
    entity.name = product.name.value;
    entity.price = product.price.amount;
    entity.sku = product.sku.value;
    entity.active = product.active;
    return entity;
  }

  /**
   * Convert TypeORM entity to domain Product.
   */
  static toDomain(entity: ProductEntity): Product {
    return Product.reconstitute(
      ProductId.from(entity.id),
      ProductName.from(entity.name),
      Money.from(entity.price),
      SKU.from(entity.sku),
      entity.active,
    );
  }
}
