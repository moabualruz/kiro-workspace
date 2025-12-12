import { Entity, Column, PrimaryColumn } from 'typeorm';

/**
 * TypeORM entity for Product persistence.
 * Separate from domain entity to maintain clean architecture.
 */
@Entity('products')
export class ProductEntity {
  @PrimaryColumn('uuid')
  id: string;

  @Column({ type: 'varchar', length: 200 })
  name: string;

  @Column({ type: 'decimal', precision: 19, scale: 2 })
  price: number;

  @Column({ type: 'varchar', length: 50, unique: true })
  sku: string;

  @Column({ type: 'boolean', default: true })
  active: boolean;
}
