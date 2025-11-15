import {
  Controller,
  Get,
  Post,
  Put,
  Body,
  Param,
  HttpCode,
  HttpStatus,
} from '@nestjs/common';
import { CommandBus, QueryBus } from '@nestjs/cqrs';
import { CreateProductCommand } from '../../application/command/create-product.command';
import { UpdateProductCommand } from '../../application/command/update-product.command';
import { GetProductQuery } from '../../application/query/get-product.query';
import { ListProductsQuery } from '../../application/query/list-products.query';
import { ProductDto } from '../../application/dto/product.dto';
import { CreateProductRequest } from './request/create-product.request';
import { UpdateProductRequest } from './request/update-product.request';

/**
 * REST controller for Product operations.
 * Primary adapter that handles HTTP requests.
 */
@Controller('products')
export class ProductController {
  constructor(
    private readonly commandBus: CommandBus,
    private readonly queryBus: QueryBus,
  ) {}

  @Post()
  @HttpCode(HttpStatus.CREATED)
  async createProduct(
    @Body() request: CreateProductRequest,
  ): Promise<ProductDto> {
    const command = new CreateProductCommand(
      request.name,
      request.price,
      request.sku,
    );
    return this.commandBus.execute(command);
  }

  @Get(':id')
  async getProduct(@Param('id') id: string): Promise<ProductDto> {
    const query = new GetProductQuery(id);
    return this.queryBus.execute(query);
  }

  @Get()
  async listProducts(): Promise<ProductDto[]> {
    const query = new ListProductsQuery();
    return this.queryBus.execute(query);
  }

  @Put(':id')
  async updateProduct(
    @Param('id') id: string,
    @Body() request: UpdateProductRequest,
  ): Promise<ProductDto> {
    const command = new UpdateProductCommand(id, request.name, request.price);
    return this.commandBus.execute(command);
  }
}
