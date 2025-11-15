/**
 * Command to update an existing product.
 */
export class UpdateProductCommand {
  constructor(
    public readonly id: string,
    public readonly name: string,
    public readonly price: number,
  ) {}
}
