/**
 * Command to create a new product.
 * Immutable command object representing the intent to create a product.
 */
export class CreateProductCommand {
  constructor(
    public readonly name: string,
    public readonly price: number,
    public readonly sku: string,
  ) {}
}
