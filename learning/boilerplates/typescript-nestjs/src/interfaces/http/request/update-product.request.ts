import { IsNotEmpty, IsNumber, IsString, MaxLength, Min } from 'class-validator';

/**
 * Request DTO for updating a product.
 */
export class UpdateProductRequest {
  @IsNotEmpty({ message: 'Product name is required' })
  @IsString()
  @MaxLength(200, { message: 'Product name cannot exceed 200 characters' })
  name: string;

  @IsNumber()
  @Min(0, { message: 'Price must be non-negative' })
  price: number;
}
