import { Money } from '../value-object/money';
import { ProductId } from '../value-object/product-id';
import { ProductName } from '../value-object/product-name';
import { SKU } from '../value-object/sku';

/**
 * Product entity representing a product in the domain.
 * Contains business logic and validation rules.
 */
export class Product {
  private constructor(
    private readonly _id: ProductId,
    private _name: ProductName,
    private _price: Money,
    private readonly _sku: SKU,
    private _active: boolean = true,
  ) {}

  /**
   * Factory method to create a new product.
   */
  static create(name: ProductName, price: Money, sku: SKU): Product {
    return new Product(ProductId.generate(), name, price, sku);
  }

  /**
   * Reconstitute a product from persistence.
   */
  static reconstitute(
    id: ProductId,
    name: ProductName,
    price: Money,
    sku: SKU,
    active: boolean,
  ): Product {
    return new Product(id, name, price, sku, active);
  }

  // Getters
  get id(): ProductId {
    return this._id;
  }

  get name(): ProductName {
    return this._name;
  }

  get price(): Money {
    return this._price;
  }

  get sku(): SKU {
    return this._sku;
  }

  get active(): boolean {
    return this._active;
  }

  /**
   * Update product name with validation.
   */
  updateName(newName: ProductName): void {
    if (!this._active) {
      throw new Error('Cannot update inactive product');
    }
    this._name = newName;
  }

  /**
   * Update product price with business rules.
   */
  updatePrice(newPrice: Money): void {
    if (!this._active) {
      throw new Error('Cannot update inactive product');
    }
    if (newPrice.isLessThan(Money.from(0))) {
      throw new Error('Price cannot be negative');
    }
    this._price = newPrice;
  }

  /**
   * Deactivate the product.
   */
  deactivate(): void {
    if (!this._active) {
      throw new Error('Product is already inactive');
    }
    this._active = false;
  }

  /**
   * Activate the product.
   */
  activate(): void {
    if (this._active) {
      throw new Error('Product is already active');
    }
    this._active = true;
  }

  /**
   * Apply a discount to the product price.
   */
  applyDiscount(discountPercentage: number): void {
    if (!this._active) {
      throw new Error('Cannot apply discount to inactive product');
    }
    if (discountPercentage < 1 || discountPercentage > 100) {
      throw new Error('Discount percentage must be between 1 and 100');
    }

    const discountMultiplier = (100 - discountPercentage) / 100;
    const newAmount = this._price.amount * discountMultiplier;
    this._price = Money.from(newAmount);
  }

  equals(other: Product): boolean {
    return this._id.equals(other._id);
  }
}
