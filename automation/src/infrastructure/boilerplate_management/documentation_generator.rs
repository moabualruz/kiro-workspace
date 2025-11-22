//! Documentation generator for enterprise boilerplates

use crate::infrastructure::boilerplate_management::{
    BoilerplateResult, DocumentationFile, GeneratedProject,
};

/// Documentation generator for enterprise projects
pub struct DocumentationGenerator;

impl DocumentationGenerator {
    /// Generate documentation for a project
    pub fn generate_documentation(
        project: &GeneratedProject,
        boilerplate_name: &str,
    ) -> BoilerplateResult<Vec<DocumentationFile>> {
        let mut docs = Vec::new();

        // Generate architecture guide
        docs.push(DocumentationFile {
            path: "docs/ARCHITECTURE.md".to_string(),
            content: Self::generate_architecture_guide(boilerplate_name),
        });

        // Generate feature guide
        docs.push(DocumentationFile {
            path: "docs/FEATURES.md".to_string(),
            content: Self::generate_feature_guide(&project.applied_standards),
        });

        // Generate security guide
        docs.push(DocumentationFile {
            path: "docs/SECURITY.md".to_string(),
            content: Self::generate_security_guide(),
        });

        // Generate compliance guide
        docs.push(DocumentationFile {
            path: "docs/COMPLIANCE.md".to_string(),
            content: Self::generate_compliance_guide(),
        });

        // Generate deployment guide
        docs.push(DocumentationFile {
            path: "docs/DEPLOYMENT.md".to_string(),
            content: Self::generate_deployment_guide(),
        });

        // Generate operations guide
        docs.push(DocumentationFile {
            path: "docs/OPERATIONS.md".to_string(),
            content: Self::generate_operations_guide(),
        });

        // Generate troubleshooting guide
        docs.push(DocumentationFile {
            path: "docs/TROUBLESHOOTING.md".to_string(),
            content: Self::generate_troubleshooting_guide(),
        });

        // Generate inline code documentation guide
        docs.push(DocumentationFile {
            path: "docs/CODE_DOCUMENTATION.md".to_string(),
            content: Self::generate_code_documentation_guide(),
        });

        // Generate README
        docs.push(DocumentationFile {
            path: "README.md".to_string(),
            content: Self::generate_readme(boilerplate_name),
        });

        Ok(docs)
    }

    /// Generate architecture guide
    fn generate_architecture_guide(boilerplate_name: &str) -> String {
        format!(
            "# Architecture Guide\n\n\
             ## Overview\n\n\
             This document describes the architecture of the {} boilerplate.\n\n\
             ## Components\n\n\
             - **API Layer**: Handles HTTP requests and responses\n\
             - **Business Logic**: Core application logic\n\
             - **Data Access**: Database operations\n\
             - **Configuration**: Application configuration\n\n\
             ## Design Patterns\n\n\
             - **Layered Architecture**: Clear separation of concerns\n\
             - **Dependency Injection**: Loose coupling between components\n\
             - **Repository Pattern**: Data access abstraction\n\n\
             ## Best Practices\n\n\
             - Follow SOLID principles\n\
             - Write testable code\n\
             - Document complex logic\n",
            boilerplate_name
        )
    }

    /// Generate feature guide
    fn generate_feature_guide(features: &[String]) -> String {
        let mut guide = "# Feature Guide\n\n## Included Features\n\n".to_string();

        for feature in features {
            guide.push_str(&format!("### {}\n\n", feature));
            guide.push_str(&format!(
                "The {} feature is included in this boilerplate.\n\n",
                feature
            ));
        }

        guide.push_str("## Configuration\n\n\
                       Each feature can be configured through the configuration files in the `config/` directory.\n");

        guide
    }

    /// Generate security guide
    fn generate_security_guide() -> String {
        "# Security Guide\n\n\
         ## Authentication\n\n\
         This boilerplate includes JWT-based authentication.\n\n\
         ## Authorization\n\n\
         Role-based access control (RBAC) is implemented.\n\n\
         ## Encryption\n\n\
         Sensitive data is encrypted using AES-256.\n\n\
         ## Best Practices\n\n\
         - Never commit secrets to version control\n\
         - Use environment variables for sensitive configuration\n\
         - Regularly update dependencies\n\
         - Implement rate limiting\n\
         - Use HTTPS for all communications\n"
            .to_string()
    }

    /// Generate compliance guide
    fn generate_compliance_guide() -> String {
        "# Compliance Guide\n\n\
         ## Audit Logging\n\n\
         All operations are logged for audit purposes.\n\n\
         ## Data Protection\n\n\
         Personal data is protected according to applicable regulations.\n\n\
         ## Retention Policies\n\n\
         Data is retained according to configured retention policies.\n\n\
         ## Compliance Checks\n\n\
         Regular compliance checks are performed to ensure adherence to standards.\n"
            .to_string()
    }

    /// Generate deployment guide
    fn generate_deployment_guide() -> String {
        "# Deployment Guide\n\n\
         ## Prerequisites\n\n\
         - Docker\n\
         - Kubernetes (optional)\n\
         - Environment variables configured\n\
         - Container registry access\n\
         - Deployment credentials\n\n\
         ## Deployment Steps\n\n\
         ### 1. Build the Docker Image\n\n\
         ```bash\n\
         docker build -t myapp:latest .\n\
         ```\n\n\
         ### 2. Push to Container Registry\n\n\
         ```bash\n\
         docker tag myapp:latest registry.example.com/myapp:latest\n\
         docker push registry.example.com/myapp:latest\n\
         ```\n\n\
         ### 3. Deploy to Kubernetes\n\n\
         ```bash\n\
         kubectl apply -f k8s/deployment.yaml\n\
         kubectl apply -f k8s/service.yaml\n\
         ```\n\n\
         ### 4. Configure Environment Variables\n\n\
         Create a ConfigMap or Secret for environment variables:\n\n\
         ```bash\n\
         kubectl create configmap app-config --from-file=.env\n\
         ```\n\n\
         ### 5. Run Database Migrations\n\n\
         ```bash\n\
         kubectl exec -it deployment/myapp -- npm run migrate\n\
         ```\n\n\
         ### 6. Verify Deployment\n\n\
         ```bash\n\
         kubectl get pods\n\
         kubectl logs deployment/myapp\n\
         kubectl port-forward svc/myapp 3000:3000\n\
         ```\n\n\
         ## Health Checks\n\n\
         The application exposes health check endpoints:\n\n\
         - `GET /health` - Basic health check\n\
         - `GET /health/ready` - Readiness probe\n\
         - `GET /health/live` - Liveness probe\n\n\
         ## Rollback Procedures\n\n\
         To rollback to a previous version:\n\n\
         ```bash\n\
         kubectl rollout history deployment/myapp\n\
         kubectl rollout undo deployment/myapp --to-revision=1\n\
         ```\n\n\
         ## Monitoring\n\n\
         Monitor application health using the provided health check endpoints and metrics.\n"
            .to_string()
    }

    /// Generate operations guide
    fn generate_operations_guide() -> String {
        "# Operations Guide\n\n\
         ## Overview\n\n\
         This guide covers day-to-day operations and maintenance of the enterprise application.\n\n\
         ## Startup and Shutdown\n\n\
         ### Starting the Application\n\n\
         ```bash\n\
         # Development\n\
         npm run dev\n\n\
         # Production\n\
         npm start\n\
         ```\n\n\
         ### Graceful Shutdown\n\n\
         The application handles SIGTERM signals for graceful shutdown:\n\n\
         ```bash\n\
         kill -TERM <pid>\n\
         ```\n\n\
         ## Configuration Management\n\n\
         ### Environment Variables\n\n\
         Key environment variables:\n\n\
         - `NODE_ENV` - Environment (development, staging, production)\n\
         - `PORT` - Application port (default: 3000)\n\
         - `DATABASE_URL` - Database connection string\n\
         - `LOG_LEVEL` - Logging level (debug, info, warn, error)\n\
         - `JWT_SECRET` - JWT signing secret\n\n\
         ### Configuration Files\n\n\
         Configuration files are located in the `config/` directory:\n\n\
         - `config/security.yaml` - Security configuration\n\
         - `config/compliance.yaml` - Compliance settings\n\
         - `config/monitoring.yaml` - Monitoring configuration\n\n\
         ## Database Operations\n\n\
         ### Running Migrations\n\n\
         ```bash\n\
         npm run migrate\n\
         npm run migrate:rollback\n\
         ```\n\n\
         ### Backup and Restore\n\n\
         ```bash\n\
         # Backup\n\
         pg_dump -U user -h localhost dbname > backup.sql\n\n\
         # Restore\n\
         psql -U user -h localhost dbname < backup.sql\n\
         ```\n\n\
         ## Log Management\n\n\
         ### Log Levels\n\n\
         - `DEBUG` - Detailed diagnostic information\n\
         - `INFO` - General informational messages\n\
         - `WARN` - Warning messages for potentially harmful situations\n\
         - `ERROR` - Error messages for error events\n\n\
         ### Log Rotation\n\n\
         Logs are automatically rotated based on size and retention policies.\n\n\
         ### Accessing Logs\n\n\
         ```bash\n\
         # View recent logs\n\
         tail -f logs/application.log\n\n\
         # Search logs\n\
         grep \"ERROR\" logs/application.log\n\
         ```\n\n\
         ## Performance Monitoring\n\n\
         ### Metrics\n\n\
         Application metrics are exposed at `/metrics` endpoint:\n\n\
         - Request count and latency\n\
         - Database query performance\n\
         - Memory and CPU usage\n\
         - Cache hit rates\n\n\
         ### Alerts\n\n\
         Configure alerts for:\n\n\
         - High error rates (> 1%)\n\
         - High latency (p95 > 1s)\n\
         - Low availability (< 99.9%)\n\
         - Resource exhaustion\n\n\
         ## Maintenance Tasks\n\n\
         ### Daily\n\n\
         - Monitor application health\n\
         - Review error logs\n\
         - Check disk space\n\n\
         ### Weekly\n\n\
         - Review performance metrics\n\
         - Check for security updates\n\
         - Verify backup integrity\n\n\
         ### Monthly\n\n\
         - Update dependencies\n\
         - Review and optimize slow queries\n\
         - Audit access logs\n\n\
         ## Incident Response\n\n\
         ### High Error Rate\n\n\
         1. Check application logs for errors\n\
         2. Verify database connectivity\n\
         3. Check external service dependencies\n\
         4. Review recent deployments\n\n\
         ### High Latency\n\n\
         1. Check database query performance\n\
         2. Review resource utilization\n\
         3. Check for network issues\n\
         4. Review application traces\n\n\
         ### Service Unavailable\n\n\
         1. Check service status\n\
         2. Verify network connectivity\n\
         3. Check resource availability\n\
         4. Review recent changes\n"
            .to_string()
    }

    /// Generate troubleshooting guide
    fn generate_troubleshooting_guide() -> String {
        "# Troubleshooting Guide\n\n\
         ## Common Issues and Solutions\n\n\
         ### Application Won't Start\n\n\
         **Symptoms**: Application fails to start or crashes immediately\n\n\
         **Solutions**:\n\n\
         1. Check environment variables are set correctly\n\
         2. Verify database connectivity\n\
         3. Check port is not already in use\n\
         4. Review application logs for errors\n\n\
         ```bash\n\
         # Check if port is in use\n\
         lsof -i :3000\n\n\
         # View application logs\n\
         tail -f logs/application.log\n\
         ```\n\n\
         ### Database Connection Errors\n\n\
         **Symptoms**: \"Cannot connect to database\" errors\n\n\
         **Solutions**:\n\n\
         1. Verify DATABASE_URL is correct\n\
         2. Check database server is running\n\
         3. Verify network connectivity to database\n\
         4. Check database credentials\n\n\
         ```bash\n\
         # Test database connection\n\
         psql -U user -h localhost -d dbname -c \"SELECT 1\"\n\
         ```\n\n\
         ### High Memory Usage\n\n\
         **Symptoms**: Application memory usage grows over time\n\n\
         **Solutions**:\n\n\
         1. Check for memory leaks in application code\n\
         2. Review cache configuration\n\
         3. Check for unbounded collections\n\
         4. Monitor garbage collection\n\n\
         ```bash\n\
         # Monitor memory usage\n\
         watch -n 1 'ps aux | grep node'\n\
         ```\n\n\
         ### High CPU Usage\n\n\
         **Symptoms**: CPU usage consistently high\n\n\
         **Solutions**:\n\n\
         1. Profile application to find hot spots\n\
         2. Check for infinite loops\n\
         3. Review database query performance\n\
         4. Check for excessive logging\n\n\
         ### Slow Requests\n\n\
         **Symptoms**: API responses are slow\n\n\
         **Solutions**:\n\n\
         1. Check database query performance\n\
         2. Review application traces\n\
         3. Check external service latency\n\
         4. Review caching strategy\n\n\
         ```bash\n\
         # View slow queries\n\
         grep \"duration\" logs/application.log | grep -E \"[0-9]{4,}ms\"\n\
         ```\n\n\
         ### Authentication Failures\n\n\
         **Symptoms**: Users cannot log in\n\n\
         **Solutions**:\n\n\
         1. Verify JWT_SECRET is set correctly\n\
         2. Check token expiration settings\n\
         3. Verify user credentials in database\n\
         4. Check authentication middleware configuration\n\n\
         ### Permission Denied Errors\n\n\
         **Symptoms**: Users get 403 Forbidden errors\n\n\
         **Solutions**:\n\n\
         1. Verify user roles and permissions\n\
         2. Check authorization rules\n\
         3. Review role-based access control configuration\n\
         4. Check resource ownership\n\n\
         ## Debugging Techniques\n\n\
         ### Enable Debug Logging\n\n\
         ```bash\n\
         LOG_LEVEL=debug npm start\n\
         ```\n\n\
         ### Use Application Traces\n\n\
         ```bash\n\
         # View traces for specific request\n\
         curl -H \"X-Trace-ID: abc123\" http://localhost:3000/api/users\n\
         grep \"abc123\" logs/trace.log\n\
         ```\n\n\
         ### Database Query Analysis\n\n\
         ```bash\n\
         # Enable query logging\n\
         SET log_statement = 'all';\n\
         ```\n\n\
         ## Getting Help\n\n\
         ### Check Logs\n\n\
         1. Application logs: `logs/application.log`\n\
         2. Error logs: `logs/error.log`\n\
         3. Audit logs: `logs/audit.log`\n\n\
         ### Contact Support\n\n\
         Include the following information:\n\n\
         1. Error message and stack trace\n\
         2. Steps to reproduce\n\
         3. Environment details (OS, Node version, etc.)\n\
         4. Recent changes or deployments\n\
         5. Relevant log excerpts\n"
            .to_string()
    }

    /// Generate code documentation guide
    fn generate_code_documentation_guide() -> String {
        "# Code Documentation Guide\n\n\
         ## Overview\n\n\
         This guide explains the inline code documentation standards used in this project.\n\n\
         ## Documentation Standards\n\n\
         ### Module Documentation\n\n\
         Every module should have a documentation comment at the top:\n\n\
         ```typescript\n\
         /**\n\
          * User management module\n\
          * \n\
          * Handles user creation, authentication, and profile management.\n\
          * Includes role-based access control and audit logging.\n\
          */\n\
         ```\n\n\
         ### Function Documentation\n\n\
         Every public function should have JSDoc comments:\n\n\
         ```typescript\n\
         /**\n\
          * Creates a new user with the given email and name\n\
          * \n\
          * @param email - User email address\n\
          * @param name - User full name\n\
          * @returns Promise resolving to the created user\n\
          * @throws UserError if email is invalid or already exists\n\
          * \n\
          * @example\n\
          * const user = await createUser('user@example.com', 'John Doe');\n\
          */\n\
         async function createUser(email: string, name: string): Promise<User> {\n\
           // Implementation\n\
         }\n\
         ```\n\n\
         ### Class Documentation\n\n\
         Classes should document their purpose and key methods:\n\n\
         ```typescript\n\
         /**\n\
          * User repository for database operations\n\
          * \n\
          * Provides methods for creating, reading, updating, and deleting users.\n\
          * Includes caching for performance optimization.\n\
          */\n\
         class UserRepository {\n\
           /**\n\
            * Find user by ID\n\
            * @param id - User ID\n\
            * @returns User or null if not found\n\
            */\n\
           async findById(id: string): Promise<User | null> {\n\
             // Implementation\n\
           }\n\
         }\n\
         ```\n\n\
         ### Complex Logic Comments\n\n\
         Add comments for complex or non-obvious logic:\n\n\
         ```typescript\n\
         // Use exponential backoff for retries to avoid overwhelming the service\n\
         const delay = Math.pow(2, retryCount) * 1000;\n\
         await sleep(delay);\n\
         ```\n\n\
         ## Enterprise Feature Documentation\n\n\
         ### Security Features\n\n\
         Document security-related code:\n\n\
         ```typescript\n\
         /**\n\
          * Validates JWT token and extracts user information\n\
          * \n\
          * Security: Verifies token signature and expiration\n\
          * @param token - JWT token string\n\
          * @returns Decoded token payload\n\
          * @throws AuthenticationError if token is invalid or expired\n\
          */\n\
         function validateToken(token: string): TokenPayload {\n\
           // Implementation\n\
         }\n\
         ```\n\n\
         ### Compliance Features\n\n\
         Document compliance-related code:\n\n\
         ```typescript\n\
         /**\n\
          * Logs user action for audit trail\n\
          * \n\
          * Compliance: Required for HIPAA/SOC2 audit logging\n\
          * @param userId - User performing the action\n\
          * @param action - Action being performed\n\
          * @param resource - Resource being accessed\n\
          */\n\
         async function auditLog(userId: string, action: string, resource: string): Promise<void> {\n\
           // Implementation\n\
         }\n\
         ```\n\n\
         ### Monitoring Features\n\n\
         Document monitoring-related code:\n\n\
         ```typescript\n\
         /**\n\
          * Records request metrics for monitoring\n\
          * \n\
          * Monitoring: Tracks request latency and error rates\n\
          * @param method - HTTP method\n\
          * @param path - Request path\n\
          * @param duration - Request duration in milliseconds\n\
          * @param status - HTTP status code\n\
          */\n\
         function recordMetric(method: string, path: string, duration: number, status: number): void {\n\
           // Implementation\n\
         }\n\
         ```\n\n\
         ## Configuration Documentation\n\n\
         ### Configuration Files\n\n\
         Document configuration options:\n\n\
         ```yaml\n\
         # Security configuration\n\
         security:\n\
           # JWT token expiration in seconds\n\
           jwt_expiration: 3600\n\
           \n\
           # Password hashing algorithm\n\
           password_algorithm: \"bcrypt\"\n\
           \n\
           # Enable HTTPS enforcement\n\
           enforce_https: true\n\
         ```\n\n\
         ## API Documentation\n\n\
         ### Endpoint Documentation\n\n\
         Document API endpoints:\n\n\
         ```typescript\n\
         /**\n\
          * GET /api/users/:id\n\
          * \n\
          * Retrieves a user by ID\n\
          * \n\
          * @param id - User ID\n\
          * @returns User object\n\
          * @throws 404 if user not found\n\
          * @throws 403 if user lacks permission\n\
          * \n\
          * @example\n\
          * GET /api/users/123\n\
          * Response: { id: \"123\", name: \"John Doe\", email: \"john@example.com\" }\n\
          */\n\
         router.get('/users/:id', async (req, res) => {\n\
           // Implementation\n\
         });\n\
         ```\n\n\
         ## Best Practices\n\n\
         1. **Keep comments up-to-date** - Update comments when code changes\n\
         2. **Explain why, not what** - Comments should explain the reasoning\n\
         3. **Use examples** - Include usage examples for complex functions\n\
         4. **Document assumptions** - Explain any assumptions made\n\
         5. **Link to resources** - Reference relevant documentation or issues\n\
         6. **Mark deprecated code** - Use @deprecated tag for old code\n\
         7. **Document errors** - Explain what errors can be thrown\n\n\
         ## Tools\n\n\
         ### Generate Documentation\n\n\
         ```bash\n\
         # Generate TypeDoc documentation\n\
         npm run docs\n\
         ```\n\n\
         ### Validate Documentation\n\n\
         ```bash\n\
         # Check for missing documentation\n\
         npm run lint:docs\n\
         ```\n"
            .to_string()
    }

    /// Generate README
    fn generate_readme(boilerplate_name: &str) -> String {
        format!(
            "# {}\n\n\
             ## Overview\n\n\
             This is an enterprise-grade boilerplate for building scalable applications.\n\n\
             ## Features\n\n\
             - Security: JWT authentication, RBAC, encryption\n\
             - Compliance: Audit logging, data protection\n\
             - Monitoring: Structured logging, metrics, tracing\n\
             - Multi-tenancy: Tenant isolation, per-tenant configuration\n\n\
             ## Getting Started\n\n\
             1. Clone the repository\n\
             2. Install dependencies\n\
             3. Configure environment variables\n\
             4. Run the application\n\n\
             ## Documentation\n\n\
             ### Architecture & Design\n\n\
             - [Architecture](docs/ARCHITECTURE.md) - System architecture and design patterns\n\
             - [Features](docs/FEATURES.md) - Included enterprise features\n\n\
             ### Security & Compliance\n\n\
             - [Security](docs/SECURITY.md) - Security features and best practices\n\
             - [Compliance](docs/COMPLIANCE.md) - Compliance requirements and audit logging\n\n\
             ### Operations & Deployment\n\n\
             - [Deployment](docs/DEPLOYMENT.md) - Deployment procedures and prerequisites\n\
             - [Operations](docs/OPERATIONS.md) - Day-to-day operations and maintenance\n\
             - [Troubleshooting](docs/TROUBLESHOOTING.md) - Common issues and solutions\n\n\
             ### Development\n\n\
             - [Code Documentation](docs/CODE_DOCUMENTATION.md) - Inline code documentation standards\n\n\
             ## Quick Links\n\n\
             - [Installation Guide](docs/DEPLOYMENT.md#prerequisites)\n\
             - [Configuration Guide](docs/OPERATIONS.md#configuration-management)\n\
             - [Troubleshooting](docs/TROUBLESHOOTING.md)\n\
             - [API Documentation](docs/ARCHITECTURE.md)\n\n\
             ## Support\n\n\
             For issues or questions, refer to the [Troubleshooting Guide](docs/TROUBLESHOOTING.md) or contact support.\n\n\
             ## License\n\n\
             MIT\n",
            boilerplate_name
        )
    }
}
