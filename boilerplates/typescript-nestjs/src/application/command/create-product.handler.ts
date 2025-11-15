import { CommandHandler, ICommandHandler } from '@nestjs/cqrs';
import { Inject } from '@nestjs/common';
import { CreateProductCommand } from './create-product.command';
import { ProductDto } from '../dto/product.dto';
import { Product } from '../../domain/model/entity/product';
import { ProductName } from '../../domain/model/value-object/product-name';
import { Money } from '../../domain/model/value-object/money';
import { SKU } from '../../domain/model/value-object/sku';
import {
  ProductRepository,
  PRODUCT_REPOSITORY,
} from '../../domain/port/product.repository';

/**
 * Command handler for creating a new product.
 * Orchestrates domain logic and persistence.
 */
@CommandHandler(CreateProductCommand)
export class CreateProductHandler
  implements ICommandHandler<CreateProductCommand, ProductDto>
{
  constructor(
    @Inject(PRODUCT_REPOSITORY)
    private readonly productRepository: ProductRepository,
  ) {}

  async execute(command: CreateProductCommand): Promise<ProductDto> {
    // Validate SKU uniqueness
    const sku = SKU.from(command.sku);
    const exists = await this.productRepository.existsBySku(sku);
    if (exists) {
      throw new Error(`Product with SKU ${command.sku} already exists`);
    }

    // Create domain entity
    const product = Product.create(
      ProductName.from(command.name),
      Money.from(command.price),
      sku,
    );

    // Persist
    const savedProduct = await this.productRepository.save(product);

    // Return DTO
    return ProductDto.from(savedProduct);
  }
}
