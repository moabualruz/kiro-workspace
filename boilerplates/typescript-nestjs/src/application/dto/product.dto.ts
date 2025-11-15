import { Product } from '../../domain/model/entity/product';

/**
 * Data Transfer Object for Product.
 * Used to transfer product data across boundaries.
 */
export class ProductDto {
  constructor(
    public readonly id: string,
    public readonly name: string,
    public readonly price: number,
    public readonly sku: string,
    public readonly active: boolean,
  ) {}

  static from(product: Product): ProductDto {
    return new ProductDto(
      product.id.toString(),
      product.name.value,
      product.price.amount,
      product.sku.value,
      product.active,
    );
  }
}
