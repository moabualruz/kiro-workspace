import { Product } from '../model/entity/product';
import { ProductId } from '../model/value-object/product-id';
import { SKU } from '../model/value-object/sku';

/**
 * Repository port (interface) for Product aggregate.
 * Defines the contract for persistence operations.
 * Implemented by infrastructure layer.
 */
export interface ProductRepository {
  /**
   * Save a product (create or update).
   */
  save(product: Product): Promise<Product>;

  /**
   * Find a product by its ID.
   */
  findById(id: ProductId): Promise<Product | null>;

  /**
   * Find a product by its SKU.
   */
  findBySku(sku: SKU): Promise<Product | null>;

  /**
   * Find all products.
   */
  findAll(): Promise<Product[]>;

  /**
   * Find all active products.
   */
  findAllActive(): Promise<Product[]>;

  /**
   * Delete a product by its ID.
   */
  deleteById(id: ProductId): Promise<void>;

  /**
   * Check if a product exists by SKU.
   */
  existsBySku(sku: SKU): Promise<boolean>;
}

export const PRODUCT_REPOSITORY = Symbol('PRODUCT_REPOSITORY');
