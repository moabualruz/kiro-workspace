import { Injectable } from '@nestjs/common';
import { InjectRepository } from '@nestjs/typeorm';
import { Repository } from 'typeorm';
import { {{EntityName}} } from '../../../domain/model/entity/{{entity-name}}';
import { {{IdType}} } from '../../../domain/model/value-object/{{id-type}}';
import { {{EntityName}}Repository } from '../../../domain/port/{{entity-name}}.repository';
import { {{EntityName}}Entity } from '../entity/{{entity-name}}.entity';
import { {{EntityName}}Mapper } from '../mapper/{{entity-name}}.mapper';

/**
 * TypeORM adapter implementing the {{EntityName}}Repository port.
 * Translates between domain and persistence layers.
 */
@Injectable()
export class TypeOrm{{EntityName}}Repository implements {{EntityName}}Repository {
  constructor(
    @InjectRepository({{EntityName}}Entity)
    private readonly repository: Repository<{{EntityName}}Entity>,
  ) {}

  async save({{entityName}}: {{EntityName}}): Promise<{{EntityName}}> {
    try {
      const entity = {{EntityName}}Mapper.toEntity({{entityName}});
      const saved = await this.repository.save(entity);
      return {{EntityName}}Mapper.toDomain(saved);
    } catch (error) {
      throw new RepositoryException(
        `Failed to save {{entityName}}: ${error.message}`,
        error,
      );
    }
  }

  async findById(id: {{IdType}}): Promise<{{EntityName}} | null> {
    try {
      const entity = await this.repository.findOne({
        where: { id: id.value },
      });
      return entity ? {{EntityName}}Mapper.toDomain(entity) : null;
    } catch (error) {
      throw new RepositoryException(
        `Failed to find {{entityName}} by id: ${error.message}`,
        error,
      );
    }
  }

  async findAll(): Promise<{{EntityName}}[]> {
    try {
      const entities = await this.repository.find();
      return entities.map((entity) => {{EntityName}}Mapper.toDomain(entity));
    } catch (error) {
      throw new RepositoryException(
        `Failed to find all {{entityName}}s: ${error.message}`,
        error,
      );
    }
  }

  async deleteById(id: {{IdType}}): Promise<void> {
    try {
      const result = await this.repository.delete(id.value);
      if (result.affected === 0) {
        throw new EntityNotFoundException(
          `{{EntityName}} with id ${id.value} not found`,
        );
      }
    } catch (error) {
      if (error instanceof EntityNotFoundException) {
        throw error;
      }
      throw new RepositoryException(
        `Failed to delete {{entityName}}: ${error.message}`,
        error,
      );
    }
  }

  async exists(id: {{IdType}}): Promise<boolean> {
    try {
      const count = await this.repository.count({
        where: { id: id.value },
      });
      return count > 0;
    } catch (error) {
      throw new RepositoryException(
        `Failed to check {{entityName}} existence: ${error.message}`,
        error,
      );
    }
  }

  // Add custom query methods here
  // Example:
  // async findBy{{Property1}}({{property1}}: {{Property1Type}}): Promise<{{EntityName}}[]> {
  //   const entities = await this.repository.find({
  //     where: { {{property1}}: {{property1}}.value },
  //   });
  //   return entities.map((entity) => {{EntityName}}Mapper.toDomain(entity));
  // }
}

/**
 * Exception thrown when repository operations fail.
 */
export class RepositoryException extends Error {
  constructor(
    message: string,
    public readonly cause?: Error,
  ) {
    super(message);
    this.name = 'RepositoryException';
  }
}

/**
 * Exception thrown when an entity is not found.
 */
export class EntityNotFoundException extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'EntityNotFoundException';
  }
}
