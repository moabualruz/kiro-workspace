import {
  IsNotEmpty,
  IsNumber,
  IsString,
  Matches,
  MaxLength,
  Min,
} from 'class-validator';

/**
 * Request DTO for creating a product.
 * Validates input at the API boundary.
 */
export class CreateProductRequest {
  @IsNotEmpty({ message: 'Product name is required' })
  @IsString()
  @MaxLength(200, { message: 'Product name cannot exceed 200 characters' })
  name: string;

  @IsNumber()
  @Min(0, { message: 'Price must be non-negative' })
  price: number;

  @IsNotEmpty({ message: 'SKU is required' })
  @IsString()
  @Matches(/^[A-Z0-9-]{3,50}$/, {
    message:
      'SKU must be 3-50 characters, uppercase letters, numbers, and hyphens only',
  })
  sku: string;
}
