# Helm 3 Best Practices

## Overview

Helm is the package manager for Kubernetes, enabling you to define, install, and upgrade complex Kubernetes applications. This guide covers best practices for creating, organizing, and maintaining Helm charts based on current industry standards (2024-2025).

## Chart Structure and Organization

### Directory Layout

Follow the standard Helm chart structure for consistency and maintainability:

```
my-chart/
├── Chart.yaml                 # Chart metadata
├── values.yaml                # Default configuration values
├── values-dev.yaml            # Environment-specific overrides
├── values-staging.yaml
├── values-prod.yaml
├── charts/                     # Dependency charts
├── templates/                  # Kubernetes resource templates
│   ├── deployment.yaml
│   ├── service.yaml
│   ├── configmap.yaml
│   ├── secret.yaml
│   ├── ingress.yaml
│   ├── hpa.yaml
│   ├── pdb.yaml               # Pod Disruption Budget
│   ├── _helpers.tpl           # Template helpers
│   └── NOTES.txt              # Post-install notes
├── crds/                       # Custom Resource Definitions
├── tests/                      # Helm tests
│   └── test-connection.yaml
└── README.md                   # Chart documentation
```

### Chart.yaml Best Practices

```yaml
apiVersion: v2                  # Use v2 (Helm 3+)
name: my-service
description: A Helm chart for my microservice
type: application               # or 'library' for shared charts
version: 1.0.0                  # Chart version (semantic versioning)
appVersion: "1.0.0"             # Application version
keywords:
  - microservice
  - api
home: https://github.com/org/repo
sources:
  - https://github.com/org/repo
maintainers:
  - name: Team Name
    email: team@example.com
dependencies:                   # Chart dependencies
  - name: postgresql
    version: "12.x.x"
    repository: https://charts.bitnami.com/bitnami
    condition: postgresql.enabled
```

## Values Management

### Values File Organization

**Principle**: Keep values organized by concern, not by resource type.

```yaml
# values.yaml - Good structure
replicaCount: 1

image:
  repository: myregistry.azurecr.io/my-service
  tag: "1.0.0"
  pullPolicy: IfNotPresent

service:
  type: ClusterIP
  port: 8080
  targetPort: 8080

ingress:
  enabled: true
  className: nginx
  hosts:
    - host: api.example.com
      paths:
        - path: /
          pathType: Prefix

resources:
  limits:
    cpu: 500m
    memory: 512Mi
  requests:
    cpu: 250m
    memory: 256Mi

autoscaling:
  enabled: true
  minReplicas: 2
  maxReplicas: 10
  targetCPUUtilizationPercentage: 80

persistence:
  enabled: false
  size: 10Gi
  storageClassName: standard

postgresql:
  enabled: true
  auth:
    username: myapp
    password: changeme
```

### Environment-Specific Values

Use separate values files for different environments:

```yaml
# values-prod.yaml
replicaCount: 3

image:
  tag: "1.0.0"
  pullPolicy: Always

resources:
  limits:
    cpu: 1000m
    memory: 1Gi
  requests:
    cpu: 500m
    memory: 512Mi

autoscaling:
  enabled: true
  minReplicas: 3
  maxReplicas: 20
  targetCPUUtilizationPercentage: 70

postgresql:
  enabled: true
  primary:
    persistence:
      enabled: true
      size: 100Gi
```

**Installation**:

```bash
helm install my-release my-chart -f values-prod.yaml
```

## Template Best Practices

### Use Helpers for Consistency

Create `_helpers.tpl` for common template functions:

```yaml
{{/*
Expand the name of the chart.
*/}}
{{- define "my-chart.name" -}}
{{- default .Chart.Name .Values.nameOverride | trunc 63 | trimSuffix "-" }}
{{- end }}

{{/*
Create a default fully qualified app name.
*/}}
{{- define "my-chart.fullname" -}}
{{- if .Values.fullnameOverride }}
{{- .Values.fullnameOverride | trunc 63 | trimSuffix "-" }}
{{- else }}
{{- $name := default .Chart.Name .Values.nameOverride }}
{{- if contains $name .Release.Name }}
{{- .Release.Name | trunc 63 | trimSuffix "-" }}
{{- else }}
{{- printf "%s-%s" .Release.Name $name | trunc 63 | trimSuffix "-" }}
{{- end }}
{{- end }}
{{- end }}

{{/*
Create chart name and version as used by the chart label.
*/}}
{{- define "my-chart.chart" -}}
{{- printf "%s-%s" .Chart.Name .Chart.Version | replace "+" "_" | trunc 63 | trimSuffix "-" }}
{{- end }}

{{/*
Common labels
*/}}
{{- define "my-chart.labels" -}}
helm.sh/chart: {{ include "my-chart.chart" . }}
{{ include "my-chart.selectorLabels" . }}
{{- if .Chart.AppVersion }}
app.kubernetes.io/version: {{ .Chart.AppVersion | quote }}
{{- end }}
app.kubernetes.io/managed-by: {{ .Release.Service }}
{{- end }}

{{/*
Selector labels
*/}}
{{- define "my-chart.selectorLabels" -}}
app.kubernetes.io/name: {{ include "my-chart.name" . }}
app.kubernetes.io/instance: {{ .Release.Name }}
{{- end }}
```

### Labels and Annotations

Always include standard Kubernetes labels:

```yaml
# templates/deployment.yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: {{ include "my-chart.fullname" . }}
  labels:
    {{- include "my-chart.labels" . | nindent 4 }}
  annotations:
    description: "My microservice deployment"
spec:
  selector:
    matchLabels:
      {{- include "my-chart.selectorLabels" . | nindent 6 }}
  template:
    metadata:
      labels:
        {{- include "my-chart.selectorLabels" . | nindent 8 }}
      annotations:
        prometheus.io/scrape: "true"
        prometheus.io/port: "8080"
        prometheus.io/path: "/metrics"
    spec:
      # ... pod spec
```

### Conditional Logic

Use conditions for optional features:

```yaml
# templates/ingress.yaml
{{- if .Values.ingress.enabled }}
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: {{ include "my-chart.fullname" . }}
  labels:
    {{- include "my-chart.labels" . | nindent 4 }}
spec:
  ingressClassName: {{ .Values.ingress.className }}
  rules:
    {{- range .Values.ingress.hosts }}
    - host: {{ .host | quote }}
      http:
        paths:
          {{- range .paths }}
          - path: {{ .path }}
            pathType: {{ .pathType }}
            backend:
              service:
                name: {{ include "my-chart.fullname" $ }}
                port:
                  number: {{ $.Values.service.port }}
          {{- end }}
    {{- end }}
{{- end }}
```

## Dependency Management

### Chart Dependencies

Declare dependencies in `Chart.yaml`:

```yaml
dependencies:
  - name: postgresql
    version: "12.x.x"
    repository: https://charts.bitnami.com/bitnami
    condition: postgresql.enabled
    tags:
      - database
  - name: redis
    version: "17.x.x"
    repository: https://charts.bitnami.com/bitnami
    condition: redis.enabled
    tags:
      - cache
```

### Update Dependencies

```bash
# Update Chart.lock
helm dependency update

# List dependencies
helm dependency list

# Build dependencies
helm dependency build
```

## Validation and Testing

### Lint Charts

```bash
# Lint for errors
helm lint my-chart

# Lint with strict mode
helm lint my-chart --strict

# Lint multiple charts
helm lint my-chart-1 my-chart-2
```

### Template Validation

```bash
# Render templates without installing
helm template my-release my-chart

# Render with specific values
helm template my-release my-chart -f values-prod.yaml

# Validate rendered YAML
helm template my-release my-chart | kubectl apply --dry-run=client -f -
```

### Helm Tests

Create tests in `templates/tests/`:

```yaml
# templates/tests/test-connection.yaml
apiVersion: v1
kind: Pod
metadata:
  name: "{{ include "my-chart.fullname" . }}-test-connection"
  labels:
    {{- include "my-chart.labels" . | nindent 4 }}
  annotations:
    "helm.sh/hook": test
spec:
  containers:
    - name: wget
      image: busybox
      command: ['wget']
      args: ['{{ include "my-chart.fullname" . }}:{{ .Values.service.port }}']
  restartPolicy: Never
```

Run tests:

```bash
helm test my-release
```

## Versioning and Releases

### Semantic Versioning

Follow semantic versioning for chart versions:

```
MAJOR.MINOR.PATCH

- MAJOR: Breaking changes to chart structure or values
- MINOR: New features, backward compatible
- PATCH: Bug fixes, backward compatible
```

### Chart Repository

Package and publish charts:

```bash
# Package chart
helm package my-chart

# Create repository index
helm repo index .

# Add repository
helm repo add myrepo https://charts.example.com

# Update repository
helm repo update
```

## Security Best Practices

### Image Pull Secrets

```yaml
# values.yaml
imagePullSecrets:
  - name: regcred

# templates/deployment.yaml
spec:
  imagePullSecrets:
    {{- toYaml .Values.imagePullSecrets | nindent 4 }}
```

### Pod Security Standards

```yaml
# templates/deployment.yaml
spec:
  securityContext:
    runAsNonRoot: true
    runAsUser: 1000
    fsGroup: 1000
  containers:
    - name: app
      securityContext:
        allowPrivilegeEscalation: false
        readOnlyRootFilesystem: true
        capabilities:
          drop:
            - ALL
```

### Resource Limits

Always define resource requests and limits:

```yaml
# values.yaml
resources:
  limits:
    cpu: 500m
    memory: 512Mi
  requests:
    cpu: 250m
    memory: 256Mi

# templates/deployment.yaml
resources:
  {{- toYaml .Values.resources | nindent 10 }}
```

## Helm Hooks

Use hooks for lifecycle management:

```yaml
# templates/pre-install-job.yaml
apiVersion: batch/v1
kind: Job
metadata:
  name: "{{ .Release.Name }}-pre-install"
  annotations:
    "helm.sh/hook": pre-install
    "helm.sh/hook-weight": "-5"
    "helm.sh/hook-delete-policy": before-hook-creation,hook-succeeded
spec:
  template:
    spec:
      containers:
        - name: pre-install
          image: myimage:latest
          command: ["/bin/sh", "-c"]
          args: ["echo 'Running pre-install tasks'"]
      restartPolicy: Never
```

Hook types:

- `pre-install`: Before chart installation
- `post-install`: After chart installation
- `pre-upgrade`: Before chart upgrade
- `post-upgrade`: After chart upgrade
- `pre-delete`: Before chart deletion
- `post-delete`: After chart deletion
- `pre-rollback`: Before chart rollback
- `post-rollback`: After chart rollback
- `test`: During `helm test`

## Library Charts

Create reusable chart libraries:

```yaml
# Chart.yaml
apiVersion: v2
name: common-library
description: Common templates and helpers
type: library
version: 1.0.0
```

Use in other charts:

```yaml
# Chart.yaml (consumer chart)
dependencies:
  - name: common-library
    version: "1.0.0"
    repository: file://../common-library
```

## References

- [Helm Official Best Practices](https://helm.sh/docs/chart_best_practices/)
- [Helm Chart Development](https://helm.sh/docs/topics/charts/)
- [Helm Template Guide](https://helm.sh/docs/chart_template_guide/)
