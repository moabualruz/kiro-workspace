import { CommandHandler, ICommandHandler } from '@nestjs/cqrs';
import { Inject, NotFoundException } from '@nestjs/common';
import { UpdateProductCommand } from './update-product.command';
import { ProductDto } from '../dto/product.dto';
import { ProductId } from '../../domain/model/value-object/product-id';
import { ProductName } from '../../domain/model/value-object/product-name';
import { Money } from '../../domain/model/value-object/money';
import {
  ProductRepository,
  PRODUCT_REPOSITORY,
} from '../../domain/port/product.repository';

/**
 * Command handler for updating an existing product.
 */
@CommandHandler(UpdateProductCommand)
export class UpdateProductHandler
  implements ICommandHandler<UpdateProductCommand, ProductDto>
{
  constructor(
    @Inject(PRODUCT_REPOSITORY)
    private readonly productRepository: ProductRepository,
  ) {}

  async execute(command: UpdateProductCommand): Promise<ProductDto> {
    const productId = ProductId.from(command.id);
    const product = await this.productRepository.findById(productId);

    if (!product) {
      throw new NotFoundException(`Product with ID ${command.id} not found`);
    }

    // Update using domain methods
    product.updateName(ProductName.from(command.name));
    product.updatePrice(Money.from(command.price));

    // Persist changes
    const updatedProduct = await this.productRepository.save(product);

    return ProductDto.from(updatedProduct);
  }
}
