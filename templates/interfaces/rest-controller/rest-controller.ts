// NestJS imports
import {
  Controller,
  Get,
  Post,
  Put,
  Delete,
  Body,
  Param,
  Query,
  HttpCode,
  HttpStatus,
  ValidationPipe,
  UsePipes,
  NotFoundException,
  BadRequestException,
  InternalServerErrorException,
} from '@nestjs/common';
import {
  ApiTags,
  ApiOperation,
  ApiResponse,
  ApiParam,
  ApiQuery,
  ApiBody,
} from '@nestjs/swagger';

// Express imports (alternative)
// import { Request, Response, NextFunction } from 'express';
// import { Router } from 'express';

import { Create{{EntityName}}UseCase } from '../../application/use-cases/create-{{entity-name}}.use-case';
import { Get{{EntityName}}UseCase } from '../../application/use-cases/get-{{entity-name}}.use-case';
import { Update{{EntityName}}UseCase } from '../../application/use-cases/update-{{entity-name}}.use-case';
import { Delete{{EntityName}}UseCase } from '../../application/use-cases/delete-{{entity-name}}.use-case';
import { List{{EntityName}}sUseCase } from '../../application/use-cases/list-{{entity-name}}s.use-case';
import { Create{{EntityName}}Command } from '../../application/commands/create-{{entity-name}}.command';
import { Update{{EntityName}}Command } from '../../application/commands/update-{{entity-name}}.command';
import { Delete{{EntityName}}Command } from '../../application/commands/delete-{{entity-name}}.command';
import { Get{{EntityName}}Query } from '../../application/queries/get-{{entity-name}}.query';
import { List{{EntityName}}sQuery } from '../../application/queries/list-{{entity-name}}s.query';
import { Create{{EntityName}}RequestDto } from './dto/create-{{entity-name}}-request.dto';
import { Update{{EntityName}}RequestDto } from './dto/update-{{entity-name}}-request.dto';
import { {{EntityName}}ResponseDto } from './dto/{{entity-name}}-response.dto';

/**
 * REST Controller for {{EntityName}} operations.
 * 
 * This controller is a primary adapter in hexagonal architecture.
 * It handles HTTP requests/responses and delegates business logic to use cases.
 * 
 * Responsibilities:
 * - Route HTTP requests to appropriate handlers
 * - Validate incoming requests
 * - Invoke application layer use cases
 * - Map domain results to HTTP responses
 * - Handle errors and return appropriate status codes
 */
@Controller('api/v1/{{entity-name}}s')
@ApiTags('{{EntityName}}')
@UsePipes(new ValidationPipe({ transform: true, whitelist: true }))
export class {{EntityName}}Controller {
  constructor(
    private readonly create{{EntityName}}UseCase: Create{{EntityName}}UseCase,
    private readonly get{{EntityName}}UseCase: Get{{EntityName}}UseCase,
    private readonly update{{EntityName}}UseCase: Update{{EntityName}}UseCase,
    private readonly delete{{EntityName}}UseCase: Delete{{EntityName}}UseCase,
    private readonly list{{EntityName}}sUseCase: List{{EntityName}}sUseCase,
  ) {}

  /**
   * Create a new {{entityName}}.
   * 
   * @param dto The {{entityName}} creation request
   * @returns The created {{entityName}}
   */
  @Post()
  @HttpCode(HttpStatus.CREATED)
  @ApiOperation({ 
    summary: 'Create a new {{entityName}}',
    description: 'Creates a new {{entityName}} with the provided data',
  })
  @ApiBody({ type: Create{{EntityName}}RequestDto })
  @ApiResponse({ 
    status: 201, 
    description: '{{EntityName}} created successfully',
    type: {{EntityName}}ResponseDto,
  })
  @ApiResponse({ status: 400, description: 'Invalid request data' })
  @ApiResponse({ status: 500, description: 'Internal server error' })
  async create{{EntityName}}(
    @Body() dto: Create{{EntityName}}RequestDto,
  ): Promise<{{EntityName}}ResponseDto> {
    try {
      const command = new Create{{EntityName}}Command(
        dto.title,
        dto.description,
        // Add other fields as needed
      );

      const {{entityName}} = await this.create{{EntityName}}UseCase.execute(command);
      return {{EntityName}}ResponseDto.fromDomain({{entityName}});
    } catch (error) {
      if (error instanceof ValidationError) {
        throw new BadRequestException(error.message);
      }
      throw new InternalServerErrorException(`Failed to create {{entityName}}: ${error.message}`);
    }
  }

  /**
   * Get a {{entityName}} by ID.
   * 
   * @param id The {{entityName}} ID
   * @returns The {{entityName}}
   */
  @Get(':id')
  @ApiOperation({ 
    summary: 'Get {{entityName}} by ID',
    description: 'Retrieves a {{entityName}} by its unique identifier',
  })
  @ApiParam({ name: 'id', description: '{{EntityName}} ID' })
  @ApiResponse({ 
    status: 200, 
    description: '{{EntityName}} found',
    type: {{EntityName}}ResponseDto,
  })
  @ApiResponse({ status: 404, description: '{{EntityName}} not found' })
  @ApiResponse({ status: 500, description: 'Internal server error' })
  async get{{EntityName}}(
    @Param('id') id: string,
  ): Promise<{{EntityName}}ResponseDto> {
    try {
      const query = new Get{{EntityName}}Query(id);
      const {{entityName}} = await this.get{{EntityName}}UseCase.execute(query);
      return {{EntityName}}ResponseDto.fromDomain({{entityName}});
    } catch (error) {
      if (error instanceof NotFoundError) {
        throw new NotFoundException(`{{EntityName}} with id ${id} not found`);
      }
      throw new InternalServerErrorException(`Failed to retrieve {{entityName}}: ${error.message}`);
    }
  }

  /**
   * List all {{entityName}}s with optional pagination.
   * 
   * @param page Page number (default: 1)
   * @param limit Page size (default: 10)
   * @returns List of {{entityName}}s
   */
  @Get()
  @ApiOperation({ 
    summary: 'List all {{entityName}}s',
    description: 'Retrieves a paginated list of {{entityName}}s',
  })
  @ApiQuery({ name: 'page', required: false, type: Number, description: 'Page number' })
  @ApiQuery({ name: 'limit', required: false, type: Number, description: 'Items per page' })
  @ApiResponse({ 
    status: 200, 
    description: '{{EntityName}}s retrieved successfully',
    type: [{{EntityName}}ResponseDto],
  })
  @ApiResponse({ status: 500, description: 'Internal server error' })
  async list{{EntityName}}s(
    @Query('page') page: number = 1,
    @Query('limit') limit: number = 10,
  ): Promise<{{EntityName}}ResponseDto[]> {
    try {
      const query = new List{{EntityName}}sQuery(page, limit);
      const {{entityName}}s = await this.list{{EntityName}}sUseCase.execute(query);
      return {{entityName}}s.map({{entityName}} => {{EntityName}}ResponseDto.fromDomain({{entityName}}));
    } catch (error) {
      throw new InternalServerErrorException(`Failed to list {{entityName}}s: ${error.message}`);
    }
  }

  /**
   * Update an existing {{entityName}}.
   * 
   * @param id The {{entityName}} ID
   * @param dto The {{entityName}} update request
   * @returns The updated {{entityName}}
   */
  @Put(':id')
  @ApiOperation({ 
    summary: 'Update {{entityName}}',
    description: 'Updates an existing {{entityName}} with the provided data',
  })
  @ApiParam({ name: 'id', description: '{{EntityName}} ID' })
  @ApiBody({ type: Update{{EntityName}}RequestDto })
  @ApiResponse({ 
    status: 200, 
    description: '{{EntityName}} updated successfully',
    type: {{EntityName}}ResponseDto,
  })
  @ApiResponse({ status: 400, description: 'Invalid request data' })
  @ApiResponse({ status: 404, description: '{{EntityName}} not found' })
  @ApiResponse({ status: 500, description: 'Internal server error' })
  async update{{EntityName}}(
    @Param('id') id: string,
    @Body() dto: Update{{EntityName}}RequestDto,
  ): Promise<{{EntityName}}ResponseDto> {
    try {
      const command = new Update{{EntityName}}Command(
        id,
        dto.title,
        dto.description,
        // Add other fields as needed
      );

      const {{entityName}} = await this.update{{EntityName}}UseCase.execute(command);
      return {{EntityName}}ResponseDto.fromDomain({{entityName}});
    } catch (error) {
      if (error instanceof NotFoundError) {
        throw new NotFoundException(`{{EntityName}} with id ${id} not found`);
      }
      if (error instanceof ValidationError) {
        throw new BadRequestException(error.message);
      }
      throw new InternalServerErrorException(`Failed to update {{entityName}}: ${error.message}`);
    }
  }

  /**
   * Delete a {{entityName}}.
   * 
   * @param id The {{entityName}} ID
   */
  @Delete(':id')
  @HttpCode(HttpStatus.NO_CONTENT)
  @ApiOperation({ 
    summary: 'Delete {{entityName}}',
    description: 'Deletes a {{entityName}} by its unique identifier',
  })
  @ApiParam({ name: 'id', description: '{{EntityName}} ID' })
  @ApiResponse({ status: 204, description: '{{EntityName}} deleted successfully' })
  @ApiResponse({ status: 404, description: '{{EntityName}} not found' })
  @ApiResponse({ status: 500, description: 'Internal server error' })
  async delete{{EntityName}}(
    @Param('id') id: string,
  ): Promise<void> {
    try {
      const command = new Delete{{EntityName}}Command(id);
      await this.delete{{EntityName}}UseCase.execute(command);
    } catch (error) {
      if (error instanceof NotFoundError) {
        throw new NotFoundException(`{{EntityName}} with id ${id} not found`);
      }
      throw new InternalServerErrorException(`Failed to delete {{entityName}}: ${error.message}`);
    }
  }
}

// ============================================================================
// Express Alternative Implementation
// ============================================================================

/*
export function create{{EntityName}}Router(
  create{{EntityName}}UseCase: Create{{EntityName}}UseCase,
  get{{EntityName}}UseCase: Get{{EntityName}}UseCase,
  update{{EntityName}}UseCase: Update{{EntityName}}UseCase,
  delete{{EntityName}}UseCase: Delete{{EntityName}}UseCase,
  list{{EntityName}}sUseCase: List{{EntityName}}sUseCase,
): Router {
  const router = Router();

  // Create {{entityName}}
  router.post('/{{entity-name}}s', async (req: Request, res: Response, next: NextFunction) => {
    try {
      const dto = req.body as Create{{EntityName}}RequestDto;
      const command = new Create{{EntityName}}Command(dto.title, dto.description);
      const {{entityName}} = await create{{EntityName}}UseCase.execute(command);
      const response = {{EntityName}}ResponseDto.fromDomain({{entityName}});
      res.status(201).json(response);
    } catch (error) {
      if (error instanceof ValidationError) {
        res.status(400).json({ error: error.message });
      } else {
        next(error);
      }
    }
  });

  // Get {{entityName}} by ID
  router.get('/{{entity-name}}s/:id', async (req: Request, res: Response, next: NextFunction) => {
    try {
      const { id } = req.params;
      const query = new Get{{EntityName}}Query(id);
      const {{entityName}} = await get{{EntityName}}UseCase.execute(query);
      const response = {{EntityName}}ResponseDto.fromDomain({{entityName}});
      res.json(response);
    } catch (error) {
      if (error instanceof NotFoundError) {
        res.status(404).json({ error: error.message });
      } else {
        next(error);
      }
    }
  });

  // List {{entityName}}s
  router.get('/{{entity-name}}s', async (req: Request, res: Response, next: NextFunction) => {
    try {
      const page = parseInt(req.query.page as string) || 1;
      const limit = parseInt(req.query.limit as string) || 10;
      const query = new List{{EntityName}}sQuery(page, limit);
      const {{entityName}}s = await list{{EntityName}}sUseCase.execute(query);
      const responses = {{entityName}}s.map({{entityName}} => {{EntityName}}ResponseDto.fromDomain({{entityName}}));
      res.json(responses);
    } catch (error) {
      next(error);
    }
  });

  // Update {{entityName}}
  router.put('/{{entity-name}}s/:id', async (req: Request, res: Response, next: NextFunction) => {
    try {
      const { id } = req.params;
      const dto = req.body as Update{{EntityName}}RequestDto;
      const command = new Update{{EntityName}}Command(id, dto.title, dto.description);
      const {{entityName}} = await update{{EntityName}}UseCase.execute(command);
      const response = {{EntityName}}ResponseDto.fromDomain({{entityName}});
      res.json(response);
    } catch (error) {
      if (error instanceof NotFoundError) {
        res.status(404).json({ error: error.message });
      } else if (error instanceof ValidationError) {
        res.status(400).json({ error: error.message });
      } else {
        next(error);
      }
    }
  });

  // Delete {{entityName}}
  router.delete('/{{entity-name}}s/:id', async (req: Request, res: Response, next: NextFunction) => {
    try {
      const { id } = req.params;
      const command = new Delete{{EntityName}}Command(id);
      await delete{{EntityName}}UseCase.execute(command);
      res.status(204).send();
    } catch (error) {
      if (error instanceof NotFoundError) {
        res.status(404).json({ error: error.message });
      } else {
        next(error);
      }
    }
  });

  return router;
}
*/

// ============================================================================
// Error Classes (if not defined elsewhere)
// ============================================================================

export class ValidationError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ValidationError';
  }
}

export class NotFoundError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'NotFoundError';
  }
}
