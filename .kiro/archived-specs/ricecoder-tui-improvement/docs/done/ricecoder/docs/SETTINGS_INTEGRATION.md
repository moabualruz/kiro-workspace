# VS Code Settings Integration

**Status**: ✅ Complete

**Date**: December 9, 2025

**Task**: 5.7 Implement VS Code settings integration

---

## Overview

This document describes the VS Code settings integration for RiceCoder. The settings manager provides:

- **Settings Loading**: Read VS Code settings for ricecoder configuration
- **Settings Validation**: Validate settings with clear error messages and remediation steps
- **Hot-Reload**: Support for runtime configuration changes without restart
- **Provider Selection**: Support for different provider strategies (LSP-first, configured-rules, builtin, generic)
- **Error Handling**: Clear error messages with actionable remediation steps

---

## Architecture

### Components

#### 1. SettingsManager (`src/settings/settingsManager.ts`)

Central manager for VS Code settings integration.

**Responsibilities**:
- Load settings from VS Code configuration
- Validate settings with clear error messages
- Watch for configuration changes
- Notify listeners of settings changes
- Provide remediation steps for invalid settings

**Key Methods**:
- `getSettings()`: Get current settings
- `validateSettings(settings)`: Validate settings and return errors/warnings
- `onSettingsChanged(callback)`: Register callback for settings changes
- `updateSetting(key, value)`: Update a specific setting
- `getSetting(key, defaultValue)`: Get a specific setting
- `dispose()`: Clean up resources

#### 2. SettingsValidator (`src/settings/settingsValidator.ts`)

Detailed validation for RiceCoder settings.

**Validation Functions**:
- `validateType(value, expectedType)`: Validate value type
- `validateNumberRange(value, min, max)`: Validate number is in range
- `validateNonEmptyString(value)`: Validate non-empty string
- `validateEnum(value, allowedValues)`: Validate enum value
- `validatePort(value)`: Validate port number (1-65535)
- `validateTimeout(value)`: Validate timeout (100-300000ms)
- `validateHostname(value)`: Validate hostname or IP address

**Error Messages**:
- `getErrorMessage(field, value, expectedType)`: Get error message
- `getRemediationMessage(field, value, expectedType)`: Get remediation steps

#### 3. Extension Integration (`src/extension.ts`)

Integration with VS Code extension lifecycle.

**Changes**:
- Initialize `SettingsManager` on activation
- Validate settings before connecting to server
- Handle settings changes with `handleSettingsChange()`
- Dispose settings manager on deactivation

---

## Configuration Schema

### Settings in `package.json`

```json
{
  "ricecoder.enabled": {
    "type": "boolean",
    "default": true,
    "description": "Enable RiceCoder extension"
  },
  "ricecoder.serverHost": {
    "type": "string",
    "default": "localhost",
    "description": "Host for RiceCoder server communication"
  },
  "ricecoder.serverPort": {
    "type": "number",
    "default": 9000,
    "minimum": 1,
    "maximum": 65535,
    "description": "Port for RiceCoder server communication (1-65535)"
  },
  "ricecoder.requestTimeout": {
    "type": "number",
    "default": 5000,
    "minimum": 100,
    "maximum": 300000,
    "description": "Request timeout in milliseconds (100-300000)"
  },
  "ricecoder.providerSelection": {
    "type": "string",
    "enum": ["lsp-first", "configured-rules", "builtin", "generic"],
    "default": "lsp-first",
    "description": "Provider selection strategy"
  },
  "ricecoder.completionEnabled": {
    "type": "boolean",
    "default": true,
    "description": "Enable code completion provider"
  },
  "ricecoder.diagnosticsEnabled": {
    "type": "boolean",
    "default": true,
    "description": "Enable diagnostics provider"
  },
  "ricecoder.hoverEnabled": {
    "type": "boolean",
    "default": true,
    "description": "Enable hover provider"
  },
  "ricecoder.debugMode": {
    "type": "boolean",
    "default": false,
    "description": "Enable debug mode for detailed logging"
  },
  "ricecoder.logLevel": {
    "type": "string",
    "enum": ["error", "warn", "info", "debug"],
    "default": "info",
    "description": "Log level: error, warn, info, or debug"
  }
}
```

---

## Usage

### Loading Settings

```typescript
import { SettingsManager } from './settings/settingsManager';

const settingsManager = new SettingsManager();
const settings = settingsManager.getSettings();

console.log(settings.serverHost);  // 'localhost'
console.log(settings.serverPort);  // 9000
```

### Validating Settings

```typescript
const validationResult = settingsManager.validateSettings(settings);

if (!validationResult.valid) {
  console.error('Validation errors:', validationResult.errors);
  // Show error messages to user
}

if (validationResult.warnings.length > 0) {
  console.warn('Validation warnings:', validationResult.warnings);
  // Show warning messages to user
}
```

### Watching for Changes

```typescript
const disposable = settingsManager.onSettingsChanged((newSettings) => {
  console.log('Settings changed:', newSettings);
  // Update providers, reconnect to server, etc.
});

// Later, dispose the listener
disposable.dispose();
```

### Updating Settings

```typescript
// Update a specific setting
await settingsManager.updateSetting('debugMode', true);

// Get a specific setting
const debugMode = settingsManager.getSetting('debugMode', false);
```

---

## Validation Rules

### Server Host

- **Type**: String
- **Validation**: Non-empty, valid hostname or IP address
- **Examples**: `localhost`, `127.0.0.1`, `example.com`
- **Error**: "Server host must be a valid hostname or IP address"
- **Remediation**: "Set ricecoder.serverHost to a valid hostname or IP address"

### Server Port

- **Type**: Integer
- **Validation**: Between 1 and 65535
- **Examples**: `9000`, `8080`, `3000`
- **Error**: "Server port must be an integer between 1 and 65535"
- **Remediation**: "Set ricecoder.serverPort to a valid port number (e.g., 9000)"

### Request Timeout

- **Type**: Integer
- **Validation**: Between 100 and 300000 milliseconds
- **Examples**: `5000`, `10000`, `30000`
- **Error**: "Request timeout must be an integer between 100 and 300000 milliseconds"
- **Remediation**: "Set ricecoder.requestTimeout to a value between 100 and 300000"

### Provider Selection

- **Type**: String (enum)
- **Validation**: One of: `lsp-first`, `configured-rules`, `builtin`, `generic`
- **Default**: `lsp-first`
- **Error**: "Provider selection must be one of: lsp-first, configured-rules, builtin, generic"
- **Remediation**: "Set ricecoder.providerSelection to one of: lsp-first, configured-rules, builtin, generic"

### Log Level

- **Type**: String (enum)
- **Validation**: One of: `error`, `warn`, `info`, `debug`
- **Default**: `info`
- **Error**: "Log level must be one of: error, warn, info, debug"
- **Remediation**: "Set ricecoder.logLevel to one of: error, warn, info, debug"

---

## Error Handling

### Validation Errors

When settings validation fails, the extension shows an error message with:
- The specific field that failed
- The invalid value
- Clear remediation steps
- Option to open settings

**Example**:
```
RiceCoder Settings Validation Failed:

serverPort: Server port must be an integer between 1 and 65535

Remediation: Set ricecoder.serverPort to a valid port number (e.g., 9000)
```

### Validation Warnings

When settings validation produces warnings, the extension shows a warning message with:
- The specific field that has a warning
- The warning message
- Suggestion for improvement

**Example**:
```
RiceCoder Settings Warnings:

requestTimeout: Request timeout is very high (> 30 seconds)

Suggestion: Consider reducing ricecoder.requestTimeout for better responsiveness
```

### Settings Change Handling

When settings change:
1. New settings are loaded from VS Code configuration
2. Settings are validated
3. If invalid, error message is shown and settings are not applied
4. If valid, settings are applied and listeners are notified
5. If warnings exist, warning message is shown

---

## Testing

### Unit Tests

Tests are located in:
- `src/settings/settingsManager.test.ts`
- `src/settings/settingsValidator.test.ts`

**Test Coverage**:
- Loading default settings
- Validating valid settings
- Rejecting invalid settings (serverHost, serverPort, requestTimeout, providerSelection, logLevel)
- Providing remediation messages
- Accepting valid hostnames and IP addresses
- Accepting all valid provider selections
- Accepting all valid log levels
- Warning on high timeout values
- Warning on debugMode without debug logLevel

**Running Tests**:
```bash
npm test
```

---

## Integration with Extension

### Activation

```typescript
export async function activate(context: vscode.ExtensionContext): Promise<void> {
  // Initialize settings manager
  settingsManager = new SettingsManager();
  const settings = settingsManager.getSettings();

  // Validate settings
  const validationResult = settingsManager.validateSettings(settings);
  if (!validationResult.valid) {
    // Show error and return
    return;
  }

  // Initialize client with validated settings
  client = new RicecoderClient(
    settings.serverHost,
    settings.serverPort,
    settings.requestTimeout
  );
  await client.connect();

  // Register settings change handler
  const settingsChangeDisposable = settingsManager.onSettingsChanged(
    async (newSettings) => {
      await handleSettingsChange(newSettings);
    }
  );
  context.subscriptions.push(settingsChangeDisposable);
}
```

### Settings Change Handler

```typescript
async function handleSettingsChange(newSettings: RicecoderSettings): Promise<void> {
  // Validate new settings
  const validationResult = settingsManager.validateSettings(newSettings);
  if (!validationResult.valid) {
    // Show error and return
    return;
  }

  // Handle enabled/disabled state
  if (!newSettings.enabled) {
    await client.disconnect();
    diagnosticsProvider.stop();
    return;
  }

  // Reconnect if server settings changed
  if (client.getHost() !== newSettings.serverHost ||
      client.getPort() !== newSettings.serverPort) {
    await client.disconnect();
    client = new RicecoderClient(
      newSettings.serverHost,
      newSettings.serverPort,
      newSettings.requestTimeout
    );
    await client.connect();
  }

  // Update request timeout
  client.setRequestTimeout(newSettings.requestTimeout);
}
```

### Deactivation

```typescript
export async function deactivate(): Promise<void> {
  if (client) {
    await client.disconnect();
  }
  if (diagnosticsProvider) {
    diagnosticsProvider.stop();
  }
  if (settingsManager) {
    settingsManager.dispose();
  }
}
```

---

## Requirements Validation

### Requirement 3.5: VS Code Settings Integration

**Acceptance Criteria**:
- ✅ Read VS Code settings for ricecoder configuration
- ✅ Support settings for provider selection, timeouts, etc.
- ✅ Validate settings and provide error messages

**Implementation**:
- ✅ `SettingsManager` reads all VS Code settings
- ✅ Settings include: serverHost, serverPort, requestTimeout, providerSelection, logLevel, debugMode, and feature toggles
- ✅ `validateSettings()` validates all settings with clear error messages and remediation steps
- ✅ Settings changes are detected and handled with hot-reload support
- ✅ Invalid settings are rejected with clear error messages

---

## Files Created

1. **`src/settings/settingsManager.ts`** (280 lines)
   - Main settings manager implementation
   - Settings loading, validation, and change handling

2. **`src/settings/settingsValidator.ts`** (180 lines)
   - Detailed validation functions
   - Error and remediation message generation
   - Validation rules for all settings

3. **`src/settings/settingsManager.test.ts`** (350 lines)
   - Unit tests for settings manager
   - Tests for loading, validation, and change handling

4. **`src/settings/settingsValidator.test.ts`** (280 lines)
   - Unit tests for settings validator
   - Tests for all validation functions

5. **`src/extension.ts`** (Updated)
   - Integrated settings manager
   - Settings validation on activation
   - Settings change handler

6. **`package.json`** (Updated)
   - Added new settings configuration options
   - Added constraints and descriptions for all settings

---

## Summary

Task 5.7 implements comprehensive VS Code settings integration for RiceCoder with:

- **Settings Manager**: Centralized management of VS Code configuration
- **Validation**: Detailed validation with clear error messages and remediation steps
- **Hot-Reload**: Support for runtime configuration changes without restart
- **Error Handling**: User-friendly error messages with actionable remediation
- **Testing**: Comprehensive unit tests for all validation functions
- **Documentation**: Clear documentation of all settings and validation rules

The implementation follows the requirements and provides a solid foundation for IDE-specific configuration support.
