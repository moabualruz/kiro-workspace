import { IQueryHandler, QueryHandler } from '@nestjs/cqrs';
import { Inject } from '@nestjs/common';
import { ListProductsQuery } from './list-products.query';
import { ProductDto } from '../dto/product.dto';
import {
  ProductRepository,
  PRODUCT_REPOSITORY,
} from '../../domain/port/product.repository';

/**
 * Query handler for listing all products.
 */
@QueryHandler(ListProductsQuery)
export class ListProductsHandler
  implements IQueryHandler<ListProductsQuery, ProductDto[]>
{
  constructor(
    @Inject(PRODUCT_REPOSITORY)
    private readonly productRepository: ProductRepository,
  ) {}

  async execute(): Promise<ProductDto[]> {
    const products = await this.productRepository.findAll();
    return products.map((product) => ProductDto.from(product));
  }
}
