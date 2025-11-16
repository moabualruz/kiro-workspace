/**
 * UI Composition Validator
 * 
 * Validates UI composition JSON files against the UI composition schema and
 * performs semantic validation checks.
 */

const Ajv = require('ajv');
const addFormats = require('ajv-formats');
const fs = require('fs');
const path = require('path');

class UICompositionValidator {
  constructor(schemaPath) {
    this.ajv = new Ajv({ allErrors: true, verbose: true });
    addFormats(this.ajv);
    
    const schemaContent = fs.readFileSync(schemaPath, 'utf8');
    this.schema = JSON.parse(schemaContent);
    this.validate = this.ajv.compile(this.schema);
  }

  /**
   * Validate a UI composition file
   * @param {string} compositionPath - Path to UI composition JSON file
   * @returns {Object} Validation result with errors array
   */
  validateFile(compositionPath) {
    try {
      const compositionContent = fs.readFileSync(compositionPath, 'utf8');
      const composition = JSON.parse(compositionContent);
      return this.validateComposition(composition);
    } catch (error) {
      return {
        valid: false,
        errors: [{
          type: 'parse-error',
          message: `Failed to parse UI composition file: ${error.message}`
        }]
      };
    }
  }

  /**
   * Validate a UI composition object
   * @param {Object} composition - UI composition object
   * @returns {Object} Validation result with errors array
   */
  validateComposition(composition) {
    const errors = [];

    // JSON Schema validation
    const valid = this.validate(composition);
    if (!valid) {
      errors.push(...this.validate.errors.map(err => ({
        type: 'schema-error',
        path: err.instancePath,
        message: err.message,
        params: err.params
      })));
    }

    // Semantic validation
    const semanticErrors = this.validateSemantics(composition);
    errors.push(...semanticErrors);

    return {
      valid: errors.length === 0,
      errors
    };
  }

  /**
   * Perform semantic validation checks
   * @param {Object} composition - UI composition object
   * @returns {Array} Array of validation errors
   */
  validateSemantics(composition) {
    const errors = [];

    // Collect all component IDs
    const componentIds = new Set();
    const collectComponentIds = (components) => {
      components.forEach(component => {
        componentIds.add(component.id);
        if (component.children) {
          collectComponentIds(component.children);
        }
      });
    };
    collectComponentIds(composition.components);

    // Check for duplicate component IDs
    const ids = [];
    const checkDuplicates = (components) => {
      components.forEach(component => {
        if (ids.includes(component.id)) {
          errors.push({
            type: 'semantic-error',
            message: `Duplicate component ID: ${component.id}`
          });
        }
        ids.push(component.id);
        if (component.children) {
          checkDuplicates(component.children);
        }
      });
    };
    checkDuplicates(composition.components);

    // Validate data bindings
    const dataModelFields = composition.dataModel ? Object.keys(composition.dataModel) : [];
    const validateBindings = (components) => {
      components.forEach(component => {
        if (component.binding) {
          const rootField = component.binding.split('.')[0];
          if (!dataModelFields.includes(rootField)) {
            errors.push({
              type: 'semantic-warning',
              message: `Component ${component.id} binds to undefined data model field: ${component.binding}`
            });
          }
        }
        if (component.children) {
          validateBindings(component.children);
        }
      });
    };
    validateBindings(composition.components);

    // Validate action references in events
    const actionIds = composition.actions ? composition.actions.map(a => a.id) : [];
    const validateActionRefs = (components) => {
      components.forEach(component => {
        if (component.events) {
          Object.values(component.events).forEach(actionId => {
            if (!actionIds.includes(actionId)) {
              errors.push({
                type: 'semantic-error',
                message: `Component ${component.id} references undefined action: ${actionId}`
              });
            }
          });
        }
        if (component.children) {
          validateActionRefs(component.children);
        }
      });
    };
    validateActionRefs(composition.components);

    // Validate form-specific requirements
    if (composition.type === 'form') {
      const hasSubmitAction = composition.actions?.some(a => a.type === 'submit' || a.type === 'api-call');
      if (!hasSubmitAction) {
        errors.push({
          type: 'semantic-warning',
          message: 'Form composition should have at least one submit or api-call action'
        });
      }
    }

    // Validate wizard-specific requirements
    if (composition.type === 'wizard') {
      const hasStepIndicator = composition.components.some(c => 
        c.id.includes('step') && c.id.includes('indicator')
      );
      if (!hasStepIndicator) {
        errors.push({
          type: 'semantic-warning',
          message: 'Wizard composition should have step indicators'
        });
      }
    }

    // Validate required fields have validation
    if (composition.dataModel) {
      Object.entries(composition.dataModel).forEach(([fieldName, fieldDef]) => {
        if (fieldDef.required) {
          const boundComponents = [];
          const findBoundComponents = (components) => {
            components.forEach(component => {
              if (component.binding === fieldName) {
                boundComponents.push(component);
              }
              if (component.children) {
                findBoundComponents(component.children);
              }
            });
          };
          findBoundComponents(composition.components);

          boundComponents.forEach(component => {
            if (!component.validation?.required) {
              errors.push({
                type: 'semantic-warning',
                message: `Component ${component.id} binds to required field ${fieldName} but doesn't have required validation`
              });
            }
          });
        }
      });
    }

    // Validate container components have children
    const validateContainers = (components) => {
      components.forEach(component => {
        if (component.type === 'container' && (!component.children || component.children.length === 0)) {
          errors.push({
            type: 'semantic-warning',
            message: `Container component ${component.id} has no children`
          });
        }
        if (component.children) {
          validateContainers(component.children);
        }
      });
    };
    validateContainers(composition.components);

    return errors;
  }
}

// CLI usage
if (require.main === module) {
  const args = process.argv.slice(2);
  if (args.length === 0) {
    console.error('Usage: node validate-ui-composition.js <composition-file.json>');
    process.exit(1);
  }

  const schemaPath = path.join(__dirname, '../ui-composition-schema.json');
  const validator = new UICompositionValidator(schemaPath);
  
  args.forEach(compositionPath => {
    console.log(`\nValidating: ${compositionPath}`);
    const result = validator.validateFile(compositionPath);
    
    if (result.valid) {
      console.log('✓ UI composition is valid');
    } else {
      console.log('✗ UI composition validation failed:');
      result.errors.forEach(err => {
        console.log(`  - [${err.type}] ${err.message}`);
        if (err.path) console.log(`    Path: ${err.path}`);
      });
      process.exit(1);
    }
  });
}

module.exports = UICompositionValidator;
