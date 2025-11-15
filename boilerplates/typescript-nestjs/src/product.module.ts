import { Module } from '@nestjs/common';
import { CqrsModule } from '@nestjs/cqrs';
import { TypeOrmModule } from '@nestjs/typeorm';
import { ProductController } from './interfaces/http/product.controller';
import { CreateProductHandler } from './application/command/create-product.handler';
import { UpdateProductHandler } from './application/command/update-product.handler';
import { GetProductHandler } from './application/query/get-product.handler';
import { ListProductsHandler } from './application/query/list-products.handler';
import { TypeOrmProductRepository } from './infrastructure/persistence/repository/typeorm-product.repository';
import { ProductEntity } from './infrastructure/persistence/entity/product.entity';
import { PRODUCT_REPOSITORY } from './domain/port/product.repository';

const CommandHandlers = [CreateProductHandler, UpdateProductHandler];
const QueryHandlers = [GetProductHandler, ListProductsHandler];

@Module({
  imports: [CqrsModule, TypeOrmModule.forFeature([ProductEntity])],
  controllers: [ProductController],
  providers: [
    ...CommandHandlers,
    ...QueryHandlers,
    {
      provide: PRODUCT_REPOSITORY,
      useClass: TypeOrmProductRepository,
    },
  ],
})
export class ProductModule {}
