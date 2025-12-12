import { Injectable } from '@nestjs/common';
import { InjectRepository } from '@nestjs/typeorm';
import { Repository } from 'typeorm';
import { Product } from '../../../domain/model/entity/product';
import { ProductId } from '../../../domain/model/value-object/product-id';
import { SKU } from '../../../domain/model/value-object/sku';
import { ProductRepository } from '../../../domain/port/product.repository';
import { ProductEntity } from '../entity/product.entity';
import { ProductMapper } from '../mapper/product.mapper';

/**
 * TypeORM adapter implementing the ProductRepository port.
 * Translates between domain and persistence layers.
 */
@Injectable()
export class TypeOrmProductRepository implements ProductRepository {
  constructor(
    @InjectRepository(ProductEntity)
    private readonly repository: Repository<ProductEntity>,
  ) {}

  async save(product: Product): Promise<Product> {
    const entity = ProductMapper.toEntity(product);
    const saved = await this.repository.save(entity);
    return ProductMapper.toDomain(saved);
  }

  async findById(id: ProductId): Promise<Product | null> {
    const entity = await this.repository.findOne({
      where: { id: id.value },
    });
    return entity ? ProductMapper.toDomain(entity) : null;
  }

  async findBySku(sku: SKU): Promise<Product | null> {
    const entity = await this.repository.findOne({
      where: { sku: sku.value },
    });
    return entity ? ProductMapper.toDomain(entity) : null;
  }

  async findAll(): Promise<Product[]> {
    const entities = await this.repository.find();
    return entities.map((entity) => ProductMapper.toDomain(entity));
  }

  async findAllActive(): Promise<Product[]> {
    const entities = await this.repository.find({
      where: { active: true },
    });
    return entities.map((entity) => ProductMapper.toDomain(entity));
  }

  async deleteById(id: ProductId): Promise<void> {
    await this.repository.delete(id.value);
  }

  async existsBySku(sku: SKU): Promise<boolean> {
    const count = await this.repository.count({
      where: { sku: sku.value },
    });
    return count > 0;
  }
}
