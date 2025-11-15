import { IQueryHandler, QueryHandler } from '@nestjs/cqrs';
import { Inject, NotFoundException } from '@nestjs/common';
import { GetProductQuery } from './get-product.query';
import { ProductDto } from '../dto/product.dto';
import { ProductId } from '../../domain/model/value-object/product-id';
import {
  ProductRepository,
  PRODUCT_REPOSITORY,
} from '../../domain/port/product.repository';

/**
 * Query handler for retrieving a product by ID.
 */
@QueryHandler(GetProductQuery)
export class GetProductHandler
  implements IQueryHandler<GetProductQuery, ProductDto>
{
  constructor(
    @Inject(PRODUCT_REPOSITORY)
    private readonly productRepository: ProductRepository,
  ) {}

  async execute(query: GetProductQuery): Promise<ProductDto> {
    const productId = ProductId.from(query.id);
    const product = await this.productRepository.findById(productId);

    if (!product) {
      throw new NotFoundException(`Product with ID ${query.id} not found`);
    }

    return ProductDto.from(product);
  }
}
