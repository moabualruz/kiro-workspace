# Kubernetes ConfigMaps and Secrets Management

## Overview

ConfigMaps and Secrets are Kubernetes objects for managing configuration and sensitive data. This guide covers best practices for managing them securely and efficiently in production environments, including external secrets operators and sealed secrets.

## ConfigMaps

### Creating ConfigMaps

**From literal values**:

```bash
kubectl create configmap app-config \
  --from-literal=database.host=postgres.default.svc.cluster.local \
  --from-literal=database.port=5432 \
  --from-literal=log.level=info
```

**From files**:

```bash
kubectl create configmap app-config \
  --from-file=config/application.properties \
  --from-file=config/logging.yaml
```

**From YAML**:

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: app-config
  namespace: prod-tenant-1
data:
  application.properties: |
    server.port=8080
    server.servlet.context-path=/api
    logging.level.root=INFO
  database.yaml: |
    host: postgres.default.svc.cluster.local
    port: 5432
    pool_size: 20
```

### Using ConfigMaps in Pods

**As environment variables**:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  containers:
    - name: app
      image: myapp:1.0.0
      env:
        - name: DATABASE_HOST
          valueFrom:
            configMapKeyRef:
              name: app-config
              key: database.host
        - name: LOG_LEVEL
          valueFrom:
            configMapKeyRef:
              name: app-config
              key: log.level
```

**As volume mounts**:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  containers:
    - name: app
      image: myapp:1.0.0
      volumeMounts:
        - name: config
          mountPath: /etc/config
          readOnly: true
  volumes:
    - name: config
      configMap:
        name: app-config
        items:
          - key: application.properties
            path: application.properties
          - key: database.yaml
            path: database.yaml
```

### ConfigMap Best Practices

1. **Keep ConfigMaps small** - Large ConfigMaps impact API server performance
2. **Use separate ConfigMaps** for different concerns (database, logging, features)
3. **Version ConfigMaps** - Include version in name or use labels
4. **Immutable ConfigMaps** - Prevent accidental modifications:

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: app-config
immutable: true
data:
  app.properties: |
    key=value
```

5. **Use labels and annotations** for organization:

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: app-config
  labels:
    app: myapp
    version: "1.0.0"
    environment: production
  annotations:
    description: "Application configuration"
    managed-by: platform-team
```

## Secrets

### Secret Types

**Opaque** (default): Arbitrary user-defined data

```yaml
apiVersion: v1
kind: Secret
metadata:
  name: db-credentials
type: Opaque
data:
  username: dXNlcm5hbWU=  # base64 encoded
  password: cGFzc3dvcmQ=  # base64 encoded
```

**kubernetes.io/service-account-token**: Service account token
**kubernetes.io/dockercfg**: Serialized Docker config
**kubernetes.io/dockerconfigjson**: Docker registry credentials
**kubernetes.io/basic-auth**: Basic authentication credentials
**kubernetes.io/ssh-auth**: SSH authentication data
**kubernetes.io/tls**: TLS certificate and key
**bootstrap.kubernetes.io/token**: Bootstrap token

### Creating Secrets

**From literal values**:

```bash
kubectl create secret generic db-credentials \
  --from-literal=username=admin \
  --from-literal=password=secretpassword
```

**From files**:

```bash
kubectl create secret generic tls-cert \
  --from-file=tls.crt=path/to/cert.crt \
  --from-file=tls.key=path/to/key.key
```

**TLS Secret**:

```bash
kubectl create secret tls my-tls-secret \
  --cert=path/to/cert.crt \
  --key=path/to/key.key
```

**Docker Registry Secret**:

```bash
kubectl create secret docker-registry regcred \
  --docker-server=myregistry.azurecr.io \
  --docker-username=username \
  --docker-password=password \
  --docker-email=user@example.com
```

### Using Secrets in Pods

**As environment variables**:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  containers:
    - name: app
      image: myapp:1.0.0
      env:
        - name: DB_USERNAME
          valueFrom:
            secretKeyRef:
              name: db-credentials
              key: username
        - name: DB_PASSWORD
          valueFrom:
            secretKeyRef:
              name: db-credentials
              key: password
```

**As volume mounts**:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  containers:
    - name: app
      image: myapp:1.0.0
      volumeMounts:
        - name: secrets
          mountPath: /etc/secrets
          readOnly: true
  volumes:
    - name: secrets
      secret:
        secretName: db-credentials
        defaultMode: 0400  # Read-only for owner
```

**Image pull secrets**:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  imagePullSecrets:
    - name: regcred
  containers:
    - name: app
      image: myregistry.azurecr.io/myapp:1.0.0
```

### Secret Best Practices

1. **Never commit secrets to Git** - Use external secret management
2. **Use immutable secrets** to prevent accidental modifications:

```yaml
apiVersion: v1
kind: Secret
metadata:
  name: db-credentials
immutable: true
type: Opaque
data:
  username: dXNlcm5hbWU=
  password: cGFzc3dvcmQ=
```

3. **Encrypt secrets at rest** - Enable encryption in etcd:

```yaml
# /etc/kubernetes/encryption-config.yaml
apiVersion: apiserver.config.k8s.io/v1
kind: EncryptionConfiguration
resources:
  - resources:
      - secrets
    providers:
      - aescbc:
          keys:
            - name: key1
              secret: <base64-encoded-32-byte-key>
      - identity: {}
```

4. **Use RBAC** to limit secret access:

```yaml
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: secret-reader
rules:
  - apiGroups: [""]
    resources: ["secrets"]
    verbs: ["get", "list"]
    resourceNames: ["db-credentials"]  # Limit to specific secrets
```

5. **Rotate secrets regularly** - Implement secret rotation policies
6. **Use separate secrets** for different concerns
7. **Set appropriate file permissions** when mounting as volumes

## External Secrets Operator (ESO)

### Overview

External Secrets Operator synchronizes secrets from external secret management systems (Vault, AWS Secrets Manager, Azure Key Vault, etc.) into Kubernetes Secrets.

### Installation

```bash
helm repo add external-secrets https://charts.external-secrets.io
helm repo update
helm install external-secrets external-secrets/external-secrets \
  -n external-secrets-system \
  --create-namespace
```

### SecretStore Configuration

**AWS Secrets Manager**:

```yaml
apiVersion: external-secrets.io/v1beta1
kind: SecretStore
metadata:
  name: aws-secret-store
  namespace: prod-tenant-1
spec:
  provider:
    aws:
      service: SecretsManager
      region: us-east-1
      auth:
        jwt:
          serviceAccountRef:
            name: external-secrets-sa
```

**HashiCorp Vault**:

```yaml
apiVersion: external-secrets.io/v1beta1
kind: SecretStore
metadata:
  name: vault-store
  namespace: prod-tenant-1
spec:
  provider:
    vault:
      server: "https://vault.example.com:8200"
      path: "secret"
      version: "v2"
      auth:
        kubernetes:
          mountPath: "kubernetes"
          role: "myapp-role"
```

**Azure Key Vault**:

```yaml
apiVersion: external-secrets.io/v1beta1
kind: SecretStore
metadata:
  name: azure-store
  namespace: prod-tenant-1
spec:
  provider:
    azurekv:
      vaultUrl: "https://myvault.vault.azure.net"
      authSecretRef:
        clientID:
          name: azure-secret
          key: client-id
        clientSecret:
          name: azure-secret
          key: client-secret
      tenantID: "tenant-id"
```

### ExternalSecret Configuration

```yaml
apiVersion: external-secrets.io/v1beta1
kind: ExternalSecret
metadata:
  name: db-credentials
  namespace: prod-tenant-1
spec:
  refreshInterval: 1h
  secretStoreRef:
    name: vault-store
    kind: SecretStore
  target:
    name: db-credentials
    creationPolicy: Owner
    template:
      engineVersion: v2
      data:
        username: "{{ .username }}"
        password: "{{ .password }}"
  data:
    - secretKey: username
      remoteRef:
        key: myapp/database
        property: username
    - secretKey: password
      remoteRef:
        key: myapp/database
        property: password
```

### ClusterSecretStore

For cluster-wide secret stores:

```yaml
apiVersion: external-secrets.io/v1beta1
kind: ClusterSecretStore
metadata:
  name: vault-cluster-store
spec:
  provider:
    vault:
      server: "https://vault.example.com:8200"
      path: "secret"
      auth:
        kubernetes:
          mountPath: "kubernetes"
          role: "myapp-role"
```

## Sealed Secrets

### Overview

Sealed Secrets encrypt Kubernetes Secrets using a public key, allowing encrypted secrets to be safely stored in Git.

### Installation

```bash
kubectl apply -f https://github.com/bitnami-labs/sealed-secrets/releases/download/v0.24.0/controller.yaml
```

### Creating Sealed Secrets

**Create a secret**:

```bash
echo -n mypassword | kubectl create secret generic db-password \
  --dry-run=client \
  --from-file=password=/dev/stdin \
  -o yaml > secret.yaml
```

**Seal the secret**:

```bash
kubeseal -f secret.yaml -w sealed-secret.yaml
```

**Apply sealed secret**:

```bash
kubectl apply -f sealed-secret.yaml
```

The sealed secret will be automatically decrypted by the Sealed Secrets controller.

### Sealed Secret Example

```yaml
apiVersion: bitnami.com/v1alpha1
kind: SealedSecret
metadata:
  name: db-credentials
  namespace: prod-tenant-1
spec:
  encryptedData:
    password: AgBvB3N5K+MQ2sFmQ...  # Encrypted data
  template:
    metadata:
      name: db-credentials
      namespace: prod-tenant-1
    type: Opaque
```

## Secret Rotation

### Automated Secret Rotation

```yaml
apiVersion: external-secrets.io/v1beta1
kind: ExternalSecret
metadata:
  name: rotating-secret
  namespace: prod-tenant-1
spec:
  refreshInterval: 24h  # Refresh every 24 hours
  secretStoreRef:
    name: vault-store
    kind: SecretStore
  target:
    name: rotating-secret
  data:
    - secretKey: api-key
      remoteRef:
        key: myapp/api-key
```

### Manual Secret Rotation

```bash
# Update secret in external store
# ESO will automatically sync the change

# Verify secret was updated
kubectl get secret rotating-secret -o yaml

# Restart pods to pick up new secret
kubectl rollout restart deployment/myapp -n prod-tenant-1
```

## Secret Scanning

### Prevent Secrets in Git

Use tools to prevent secrets from being committed:

```bash
# Install git-secrets
brew install git-secrets

# Configure for repository
git secrets --install
git secrets --register-aws

# Scan for secrets
git secrets --scan
```

### Kubernetes Secret Scanning

```bash
# Find all secrets in cluster
kubectl get secrets --all-namespaces

# Audit secret access
kubectl get events --all-namespaces --field-selector involvedObject.kind=Secret
```

## Best Practices Summary

1. **Never store secrets in ConfigMaps** - Use Secrets or external secret management
2. **Use External Secrets Operator** for centralized secret management
3. **Encrypt secrets at rest** in etcd
4. **Implement RBAC** to limit secret access
5. **Use immutable secrets** to prevent accidental modifications
6. **Rotate secrets regularly** - Implement automated rotation
7. **Use sealed secrets** for GitOps workflows
8. **Scan for secrets** before committing to Git
9. **Audit secret access** for compliance
10. **Use separate secrets** for different concerns and environments

## References

- [Kubernetes Secrets](https://kubernetes.io/docs/concepts/configuration/secret/)
- [Kubernetes ConfigMaps](https://kubernetes.io/docs/concepts/configuration/configmap/)
- [External Secrets Operator](https://external-secrets.io/)
- [Sealed Secrets](https://github.com/bitnami-labs/sealed-secrets)
- [Kubernetes Encryption at Rest](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/)
