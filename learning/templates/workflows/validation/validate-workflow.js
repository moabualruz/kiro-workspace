/**
 * Workflow Definition Validator
 *
 * Validates workflow JSON files against the workflow schema and performs
 * semantic validation checks.
 */

const Ajv = require("ajv");
const addFormats = require("ajv-formats");
const fs = require("fs");
const path = require("path");

class WorkflowValidator {
  constructor(schemaPath) {
    this.ajv = new Ajv({ allErrors: true, verbose: true });
    addFormats(this.ajv);

    const schemaContent = fs.readFileSync(schemaPath, "utf8");
    this.schema = JSON.parse(schemaContent);
    this.validate = this.ajv.compile(this.schema);
  }

  /**
   * Validate a workflow definition file
   * @param {string} workflowPath - Path to workflow JSON file
   * @returns {Object} Validation result with errors array
   */
  validateFile(workflowPath) {
    try {
      const workflowContent = fs.readFileSync(workflowPath, "utf8");
      const workflow = JSON.parse(workflowContent);
      return this.validateWorkflow(workflow);
    } catch (error) {
      return {
        valid: false,
        errors: [
          {
            type: "parse-error",
            message: `Failed to parse workflow file: ${error.message}`,
          },
        ],
      };
    }
  }

  /**
   * Validate a workflow definition object
   * @param {Object} workflow - Workflow definition object
   * @returns {Object} Validation result with errors array
   */
  validateWorkflow(workflow) {
    const errors = [];

    // JSON Schema validation
    const valid = this.validate(workflow);
    if (!valid) {
      errors.push(
        ...this.validate.errors.map((err) => ({
          type: "schema-error",
          path: err.instancePath,
          message: err.message,
          params: err.params,
        }))
      );
    }

    // Semantic validation
    const semanticErrors = this.validateSemantics(workflow);
    errors.push(...semanticErrors);

    return {
      valid: errors.length === 0,
      errors,
    };
  }

  /**
   * Perform semantic validation checks
   * @param {Object} workflow - Workflow definition object
   * @returns {Array} Array of validation errors
   */
  validateSemantics(workflow) {
    const errors = [];

    // Check for at least one start event
    const startEvents = workflow.nodes.filter((n) => n.type === "startEvent");
    if (startEvents.length === 0) {
      errors.push({
        type: "semantic-error",
        message: "Workflow must have at least one start event",
      });
    }

    // Check for at least one end event
    const endEvents = workflow.nodes.filter((n) => n.type === "endEvent");
    if (endEvents.length === 0) {
      errors.push({
        type: "semantic-error",
        message: "Workflow must have at least one end event",
      });
    }

    // Check for duplicate node IDs
    const nodeIds = workflow.nodes.map((n) => n.id);
    const duplicateIds = nodeIds.filter(
      (id, index) => nodeIds.indexOf(id) !== index
    );
    if (duplicateIds.length > 0) {
      errors.push({
        type: "semantic-error",
        message: `Duplicate node IDs found: ${duplicateIds.join(", ")}`,
      });
    }

    // Validate edge references
    workflow.edges.forEach((edge) => {
      if (!nodeIds.includes(edge.source)) {
        errors.push({
          type: "semantic-error",
          message: `Edge ${edge.id} references unknown source node: ${edge.source}`,
        });
      }
      if (!nodeIds.includes(edge.target)) {
        errors.push({
          type: "semantic-error",
          message: `Edge ${edge.id} references unknown target node: ${edge.target}`,
        });
      }
    });

    // Check for unreachable nodes
    const reachableNodes = this.findReachableNodes(workflow);
    workflow.nodes.forEach((node) => {
      if (node.type !== "startEvent" && !reachableNodes.has(node.id)) {
        errors.push({
          type: "semantic-warning",
          message: `Node ${node.id} is unreachable from any start event`,
        });
      }
    });

    // Check for nodes with no outgoing edges (except end events)
    const nodesWithOutgoing = new Set(workflow.edges.map((e) => e.source));
    workflow.nodes.forEach((node) => {
      if (node.type !== "endEvent" && !nodesWithOutgoing.has(node.id)) {
        errors.push({
          type: "semantic-warning",
          message: `Node ${node.id} has no outgoing edges`,
        });
      }
    });

    // Validate gateway conditions
    const gateways = workflow.nodes.filter(
      (n) => n.type === "exclusiveGateway" || n.type === "inclusiveGateway"
    );
    gateways.forEach((gateway) => {
      const outgoingEdges = workflow.edges.filter(
        (e) => e.source === gateway.id
      );
      if (outgoingEdges.length === 0) {
        errors.push({
          type: "semantic-error",
          message: `Gateway ${gateway.id} has no outgoing edges`,
        });
      }

      // Check for default edge if specified
      if (gateway.properties?.default) {
        const defaultEdge = outgoingEdges.find(
          (e) => e.id === gateway.properties.default
        );
        if (!defaultEdge) {
          errors.push({
            type: "semantic-error",
            message: `Gateway ${gateway.id} specifies non-existent default edge: ${gateway.properties.default}`,
          });
        }
      }
    });

    return errors;
  }

  /**
   * Find all nodes reachable from start events
   * @param {Object} workflow - Workflow definition object
   * @returns {Set} Set of reachable node IDs
   */
  findReachableNodes(workflow) {
    const reachable = new Set();
    const startEvents = workflow.nodes.filter((n) => n.type === "startEvent");

    const visit = (nodeId) => {
      if (reachable.has(nodeId)) return;
      reachable.add(nodeId);

      const outgoingEdges = workflow.edges.filter((e) => e.source === nodeId);
      outgoingEdges.forEach((edge) => visit(edge.target));
    };

    startEvents.forEach((start) => visit(start.id));
    return reachable;
  }
}

// CLI usage
if (require.main === module) {
  const args = process.argv.slice(2);
  if (args.length === 0) {
    console.error("Usage: node validate-workflow.js <workflow-file.json>");
    process.exit(1);
  }

  const schemaPath = path.join(__dirname, "../workflow-schema.json");
  const validator = new WorkflowValidator(schemaPath);

  args.forEach((workflowPath) => {
    console.log(`\nValidating: ${workflowPath}`);
    const result = validator.validateFile(workflowPath);

    if (result.valid) {
      console.log("✓ Workflow is valid");
    } else {
      console.log("✗ Workflow validation failed:");
      result.errors.forEach((err) => {
        console.log(`  - [${err.type}] ${err.message}`);
        if (err.path) console.log(`    Path: ${err.path}`);
      });
      process.exit(1);
    }
  });
}

module.exports = WorkflowValidator;
