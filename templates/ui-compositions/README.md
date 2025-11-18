# UI Composition Templates

This directory contains JSON Schema definitions, examples, validation scripts, and code generation templates for dynamic UI compositions.

## Overview

The UI composition system enables you to define user interfaces declaratively using JSON, making it easy to generate forms, dashboards, lists, and wizards dynamically without writing UI code.

## Directory Structure

```
ui-compositions/
├── ui-composition-schema.json    # JSON Schema for UI compositions
├── examples/                     # Example UI compositions
│   ├── user-registration-form.json    # Registration form with validation
│   ├── analytics-dashboard.json       # Dashboard with charts and metrics
│   ├── product-list.json              # Filterable product list
│   └── project-setup-wizard.json      # Multi-step wizard
├── validation/                   # Validation scripts
│   └── validate-ui-composition.js     # Node.js validator
├── codegen/                      # Code generation templates
│   └── ui-to-flutter/            # Generate Flutter widgets
│       └── generated_form.dart.template
└── UI-COMPONENTS.md              # Component registry documentation
```

## UI Composition Schema

The UI composition schema (`ui-composition-schema.json`) defines the structure for UI definitions using JSON Schema Draft 7.

### Key Components

1. **Composition Metadata**: ID, name, version, type, description
2. **Data Model**: Typed fields with validation rules
3. **Components**: UI elements with properties and bindings
4. **Layout**: Layout configuration (vertical, horizontal, grid, flex)
5. **Validation**: Form-level and component-level validation
6. **Actions**: User actions (submit, navigate, API calls)
7. **Styling**: Theme and custom styles

### Composition Types

- `form`: Data entry forms with validation
- `dashboard`: Metrics and data visualization
- `list`: Filterable and sortable data lists
- `wizard`: Multi-step guided processes
- `detail`: Detail/view pages
- `dialog`: Modal dialogs and popups

## Component Types

### Input Components

- `text-input`: Single-line text input
- `email-input`: Email input with validation
- `password-input`: Password input with strength indicator
- `number-input`: Numeric input
- `textarea`: Multi-line text input
- `select`: Dropdown selection
- `multi-select`: Multiple selection dropdown
- `checkbox`: Single checkbox
- `radio-group`: Radio button group
- `date-picker`: Date selection
- `time-picker`: Time selection
- `datetime-picker`: Date and time selection
- `file-upload`: File upload with preview

### Display Components

- `label`: Text label with formatting
- `heading`: Heading (h1-h6)
- `paragraph`: Paragraph text
- `divider`: Visual separator

### Layout Components

- `container`: Generic container with layout
- `card`: Card with title and content
- `tabs`: Tabbed interface
- `accordion`: Collapsible sections

### Data Display

- `table`: Data table with sorting and pagination
- `list`: List of items
- `grid`: Grid of items
- `chart`: Charts (line, bar, pie, etc.)

### Interactive

- `button`: Action button

See [UI-COMPONENTS.md](./UI-COMPONENTS.md) for detailed component documentation.

## Data Binding

### Simple Binding

```json
{
  "id": "email-input",
  "type": "email-input",
  "binding": "email"
}
```

### Nested Binding

```json
{
  "id": "street-input",
  "type": "text-input",
  "binding": "address.street"
}
```

### Expression Binding

```json
{
  "id": "full-name",
  "type": "label",
  "properties": {
    "text": "${firstName} ${lastName}"
  }
}
```

### Conditional Visibility

```json
{
  "id": "premium-section",
  "type": "container",
  "visibility": {
    "condition": "${plan === 'premium'}",
    "default": false
  }
}
```

## Validation

### Field Validation

```json
{
  "id": "email-input",
  "type": "email-input",
  "binding": "email",
  "validation": {
    "required": true,
    "rules": [
      {
        "type": "email",
        "message": "Please enter a valid email"
      },
      {
        "type": "pattern",
        "value": "^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$",
        "message": "Invalid email format"
      }
    ]
  }
}
```

### Form Validation

```json
{
  "validation": {
    "rules": [
      {
        "type": "custom",
        "expression": "password === confirmPassword",
        "message": "Passwords must match"
      }
    ],
    "onSubmit": "validate-all"
  }
}
```

## Actions

### API Call

```json
{
  "id": "submit-form",
  "type": "api-call",
  "properties": {
    "method": "POST",
    "url": "/api/users",
    "body": {
      "email": "${email}",
      "name": "${name}"
    },
    "onSuccess": {
      "action": "navigate",
      "url": "/success"
    },
    "onError": {
      "action": "show-error",
      "message": "Submission failed"
    }
  }
}
```

### Navigation

```json
{
  "id": "go-back",
  "type": "navigate",
  "properties": {
    "url": "/previous-page"
  }
}
```

### Custom Action

```json
{
  "id": "custom-handler",
  "type": "custom",
  "properties": {
    "handler": "myCustomFunction"
  }
}
```

## Validation

### Using the Validator

```bash
# Install dependencies
npm install ajv ajv-formats

# Validate a UI composition
node validation/validate-ui-composition.js examples/user-registration-form.json
```

### Validation Checks

The validator performs:

1. **JSON Schema Validation**: Ensures structure matches schema
2. **Semantic Validation**:
   - No duplicate component IDs
   - Data bindings reference defined fields
   - Action references are valid
   - Required fields have validation
   - Containers have children
   - Form compositions have submit actions
   - Wizard compositions have step indicators

## Code Generation

### UI to Flutter

Generate Flutter widgets from UI compositions:

```bash
# Using Handlebars template engine
handlebars ui-composition.json \
  --template codegen/ui-to-flutter/generated_form.dart.template \
  --output lib/screens/generated_form.dart
```

The generated code includes:

- Flutter widget class
- Form state management with hooks
- Text controllers for inputs
- Validation logic
- Event handlers
- API integration
- Responsive layout

### Template Variables

Templates use Handlebars syntax with these variables:

- `{{compositionId}}`: Composition identifier
- `{{compositionName}}`: Human-readable name
- `{{compositionVersion}}`: Semantic version
- `{{compositionDescription}}`: Description
- `{{dataModel}}`: Data model fields
- `{{components}}`: UI components array
- `{{actions}}`: Actions array
- `{{layout}}`: Layout configuration

## Example Compositions

### 1. User Registration Form

**Use Case**: User registration with validation

**Features**:

- Email and password inputs with validation
- Password strength indicator
- Confirm password matching
- Name and phone inputs
- Date of birth picker with age validation
- Terms and conditions checkbox
- Newsletter opt-in
- Form submission with API call

**File**: `examples/user-registration-form.json`

### 2. Analytics Dashboard

**Use Case**: Real-time analytics dashboard

**Features**:

- Date range picker
- Metric cards (users, revenue, conversion)
- Line chart for user growth
- Pie chart for revenue by category
- Data table for top products
- Responsive grid layout
- Data refresh action

**File**: `examples/analytics-dashboard.json`

### 3. Product List

**Use Case**: Filterable product catalog

**Features**:

- Search input with debouncing
- Category filter dropdown
- Price range filters
- Sort by multiple fields
- Grid/list view toggle
- Pagination
- Product cards with images
- Stock status badges

**File**: `examples/product-list.json`

### 4. Project Setup Wizard

**Use Case**: Multi-step project creation

**Features**:

- 5-step wizard with progress indicator
- Step validation before proceeding
- Basic info (name, type)
- Configuration (framework, features)
- Team member management
- Repository setup
- Deployment configuration
- Confirmation dialog
- API submission

**File**: `examples/project-setup-wizard.json`

## Best Practices

### Composition Design

1. **Define Data Model First**: Always define the data model before components
2. **Use Semantic IDs**: Component IDs should be descriptive (kebab-case)
3. **Group Related Fields**: Use containers to organize related inputs
4. **Provide Help Text**: Add placeholder and help text for clarity
5. **Validate Early**: Add validation rules to prevent errors

### Component Organization

1. **Logical Flow**: Arrange components in logical order
2. **Visual Hierarchy**: Use headings and dividers for sections
3. **Consistent Spacing**: Use consistent spacing between components
4. **Responsive Layout**: Design for multiple screen sizes
5. **Accessibility**: Always provide labels and ARIA attributes

### Validation

1. **Client-Side First**: Validate on client before API calls
2. **Clear Messages**: Provide helpful, specific error messages
3. **Real-Time Feedback**: Validate as user types when appropriate
4. **Required Fields**: Mark required fields clearly
5. **Pattern Matching**: Use regex patterns for format validation

### Performance

1. **Lazy Loading**: Load large datasets on demand
2. **Debounce Input**: Debounce search and filter inputs (300ms)
3. **Virtual Scrolling**: Use for long lists (>100 items)
4. **Optimize Re-renders**: Minimize unnecessary updates
5. **Cache Data**: Cache API responses when appropriate

### Accessibility

1. **Labels**: Always provide labels for inputs
2. **ARIA Attributes**: Use appropriate ARIA roles and attributes
3. **Keyboard Navigation**: Ensure full keyboard accessibility
4. **Focus Management**: Manage focus appropriately
5. **Error Announcements**: Announce errors to screen readers
6. **Color Contrast**: Ensure sufficient color contrast
7. **Touch Targets**: Make touch targets at least 44x44px

## Integration

### Flutter Integration

```dart
import 'package:flutter/material.dart';
import 'generated_form.dart';

class MyApp extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      home: UserRegistrationFormScreen(),
    );
  }
}
```

### React Integration

```typescript
import { DynamicForm } from './components/DynamicForm';
import compositionData from './compositions/user-registration-form.json';

function App() {
  return (
    <DynamicForm 
      composition={compositionData}
      onSubmit={handleSubmit}
    />
  );
}
```

### Vue Integration

```vue
<template>
  <DynamicForm 
    :composition="compositionData"
    @submit="handleSubmit"
  />
</template>

<script>
import DynamicForm from './components/DynamicForm.vue';
import compositionData from './compositions/user-registration-form.json';

export default {
  components: { DynamicForm },
  data() {
    return { compositionData };
  }
};
</script>
```

## Testing

### Unit Tests

Test individual components:

```typescript
describe('DynamicForm', () => {
  it('renders all components', () => {
    const composition = loadComposition('user-registration-form.json');
    const form = render(<DynamicForm composition={composition} />);
    
    expect(form.getByLabelText('Email Address')).toBeInTheDocument();
    expect(form.getByLabelText('Password')).toBeInTheDocument();
  });
  
  it('validates required fields', async () => {
    const composition = loadComposition('user-registration-form.json');
    const form = render(<DynamicForm composition={composition} />);
    
    fireEvent.click(form.getByText('Create Account'));
    
    await waitFor(() => {
      expect(form.getByText('Email Address is required')).toBeInTheDocument();
    });
  });
});
```

### Integration Tests

Test complete flows:

```typescript
describe('User Registration Flow', () => {
  it('completes registration successfully', async () => {
    const composition = loadComposition('user-registration-form.json');
    const form = render(<DynamicForm composition={composition} />);
    
    // Fill form
    fireEvent.change(form.getByLabelText('Email Address'), {
      target: { value: 'user@example.com' }
    });
    fireEvent.change(form.getByLabelText('Password'), {
      target: { value: 'SecurePass123!' }
    });
    
    // Submit
    fireEvent.click(form.getByText('Create Account'));
    
    // Verify API call
    await waitFor(() => {
      expect(mockApiClient.post).toHaveBeenCalledWith('/api/users/register', {
        email: 'user@example.com',
        password: 'SecurePass123!'
      });
    });
  });
});
```

## Resources

- [JSON Schema Documentation](https://json-schema.org/)
- [Material Design Guidelines](https://material.io/design)
- [WCAG Accessibility Guidelines](https://www.w3.org/WAI/WCAG21/quickref/)
- [Flutter Widget Catalog](https://flutter.dev/docs/development/ui/widgets)

## Related Documentation

- [UI Component Registry](./UI-COMPONENTS.md)
- [Validation Guide](./validation/)
- [Code Generation](./codegen/)
- [Example Compositions](./examples/)
