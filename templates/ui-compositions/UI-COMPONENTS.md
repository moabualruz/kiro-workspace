# UI Component Registry and Binding Patterns

This document describes the UI component registry, data binding patterns, and best practices for creating dynamic UI compositions.

## Component Registry

The UI composition system provides a comprehensive set of components that can be dynamically rendered based on JSON definitions.

### Input Components

#### Text Input

```json
{
  "id": "email-input",
  "type": "text-input",
  "label": "Email Address",
  "binding": "user.email",
  "properties": {
    "placeholder": "you@example.com",
    "autocomplete": "email"
  },
  "validation": {
    "required": true,
    "rules": [
      {
        "type": "pattern",
        "value": "^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$",
        "message": "Please enter a valid email address"
      }
    ]
  }
}
```

**Properties**:

- `placeholder`: Placeholder text
- `autocomplete`: HTML autocomplete attribute
- `maxLength`: Maximum character length
- `disabled`: Whether input is disabled

#### Email Input

Specialized text input with email validation and keyboard type.

#### Password Input

```json
{
  "id": "password-input",
  "type": "password-input",
  "label": "Password",
  "binding": "password",
  "properties": {
    "showStrengthIndicator": true,
    "autocomplete": "new-password"
  }
}
```

**Properties**:

- `showStrengthIndicator`: Display password strength meter
- `showToggle`: Show/hide password toggle button

#### Number Input

```json
{
  "id": "age-input",
  "type": "number-input",
  "label": "Age",
  "binding": "user.age",
  "properties": {
    "min": 0,
    "max": 120,
    "step": 1
  }
}
```

#### Textarea

```json
{
  "id": "description-input",
  "type": "textarea",
  "label": "Description",
  "binding": "description",
  "properties": {
    "rows": 4,
    "maxLength": 500
  }
}
```

### Selection Components

#### Select (Dropdown)

```json
{
  "id": "country-select",
  "type": "select",
  "label": "Country",
  "binding": "address.country",
  "properties": {
    "placeholder": "Select a country",
    "options": [
      { "value": "us", "label": "United States" },
      { "value": "ca", "label": "Canada" },
      { "value": "uk", "label": "United Kingdom" }
    ],
    "searchable": true
  }
}
```

**Properties**:

- `options`: Array of {value, label} objects
- `searchable`: Enable search/filter
- `multiple`: Allow multiple selections (use `multi-select` type instead)

#### Multi-Select

```json
{
  "id": "skills-select",
  "type": "multi-select",
  "label": "Skills",
  "binding": "user.skills",
  "properties": {
    "options": [
      { "value": "js", "label": "JavaScript" },
      { "value": "py", "label": "Python" },
      { "value": "go", "label": "Go" }
    ],
    "maxSelections": 5
  }
}
```

#### Radio Group

```json
{
  "id": "plan-select",
  "type": "radio-group",
  "label": "Select Plan",
  "binding": "subscription.plan",
  "properties": {
    "options": [
      { 
        "value": "free", 
        "label": "Free", 
        "description": "Basic features" 
      },
      { 
        "value": "pro", 
        "label": "Pro", 
        "description": "Advanced features" 
      }
    ],
    "layout": "vertical"
  }
}
```

**Properties**:

- `layout`: "horizontal" or "vertical"
- `options`: Array with optional description field

#### Checkbox

```json
{
  "id": "terms-checkbox",
  "type": "checkbox",
  "label": "I agree to the Terms and Conditions",
  "binding": "agreeToTerms",
  "properties": {
    "linkText": "Terms and Conditions",
    "linkUrl": "/terms"
  }
}
```

### Date/Time Components

#### Date Picker

```json
{
  "id": "dob-picker",
  "type": "date-picker",
  "label": "Date of Birth",
  "binding": "user.dateOfBirth",
  "properties": {
    "minDate": "1900-01-01",
    "maxDate": "today",
    "format": "YYYY-MM-DD"
  }
}
```

**Properties**:

- `minDate`: Minimum selectable date
- `maxDate`: Maximum selectable date
- `format`: Date format string
- `yearRange`: Range of years to display

#### Time Picker

```json
{
  "id": "appointment-time",
  "type": "time-picker",
  "label": "Appointment Time",
  "binding": "appointment.time",
  "properties": {
    "format": "12h",
    "step": 15
  }
}
```

#### DateTime Picker

Combined date and time picker.

### File Upload

```json
{
  "id": "avatar-upload",
  "type": "file-upload",
  "label": "Profile Picture",
  "binding": "user.avatar",
  "properties": {
    "accept": "image/*",
    "maxSize": 5242880,
    "multiple": false,
    "preview": true
  }
}
```

**Properties**:

- `accept`: MIME types to accept
- `maxSize`: Maximum file size in bytes
- `multiple`: Allow multiple files
- `preview`: Show image preview

### Display Components

#### Label

```json
{
  "id": "total-label",
  "type": "label",
  "binding": "order.total",
  "properties": {
    "format": "currency",
    "currency": "USD",
    "fontSize": "24px",
    "fontWeight": "bold"
  }
}
```

**Format Options**:

- `number`: Format as number with thousands separator
- `currency`: Format as currency
- `percentage`: Format as percentage
- `date`: Format as date
- `datetime`: Format as date and time

#### Heading

```json
{
  "id": "page-title",
  "type": "heading",
  "properties": {
    "level": 1,
    "text": "Dashboard"
  }
}
```

**Properties**:

- `level`: 1-6 (h1-h6)
- `text`: Heading text (supports expressions)

#### Paragraph

```json
{
  "id": "description",
  "type": "paragraph",
  "properties": {
    "text": "Welcome to the dashboard",
    "maxLines": 3,
    "ellipsis": true
  }
}
```

#### Divider

```json
{
  "id": "section-divider",
  "type": "divider",
  "styling": {
    "style": {
      "margin": "24px 0"
    }
  }
}
```

### Layout Components

#### Container

```json
{
  "id": "form-row",
  "type": "container",
  "properties": {
    "layout": "horizontal",
    "gap": "16px",
    "justifyContent": "space-between",
    "alignItems": "center"
  },
  "children": [
    // Child components
  ]
}
```

**Layout Types**:

- `vertical`: Stack children vertically (default)
- `horizontal`: Arrange children horizontally
- `grid`: CSS Grid layout
- `flex`: Flexbox layout
- `absolute`: Absolute positioning

**Properties**:

- `gap`: Space between children
- `padding`: Internal padding
- `justifyContent`: Main axis alignment
- `alignItems`: Cross axis alignment
- `wrap`: Whether to wrap children

#### Card

```json
{
  "id": "stats-card",
  "type": "card",
  "properties": {
    "title": "Total Users",
    "icon": "users",
    "hoverable": true,
    "clickable": true
  },
  "children": [
    // Card content
  ]
}
```

**Properties**:

- `title`: Card title
- `icon`: Icon name
- `hoverable`: Show hover effect
- `clickable`: Show pointer cursor
- `padding`: Internal padding

### Data Display Components

#### Table

```json
{
  "id": "users-table",
  "type": "table",
  "binding": "users",
  "properties": {
    "columns": [
      {
        "field": "name",
        "header": "Name",
        "sortable": true,
        "width": "200px"
      },
      {
        "field": "email",
        "header": "Email",
        "sortable": true
      },
      {
        "field": "createdAt",
        "header": "Created",
        "sortable": true,
        "format": "date"
      }
    ],
    "pagination": true,
    "pageSize": 10,
    "striped": true,
    "hoverable": true,
    "selectable": true
  }
}
```

**Column Properties**:

- `field`: Data field name
- `header`: Column header text
- `sortable`: Enable sorting
- `width`: Column width
- `format`: Value format (number, currency, date, etc.)
- `align`: Text alignment (left, center, right)

#### List

```json
{
  "id": "notifications-list",
  "type": "list",
  "binding": "notifications",
  "properties": {
    "itemTemplate": "notification-item",
    "emptyMessage": "No notifications",
    "dividers": true
  }
}
```

#### Grid

```json
{
  "id": "products-grid",
  "type": "grid",
  "binding": "products",
  "properties": {
    "columns": 4,
    "gap": "16px",
    "itemTemplate": "product-card"
  }
}
```

### Interactive Components

#### Button

```json
{
  "id": "submit-button",
  "type": "button",
  "label": "Submit",
  "properties": {
    "variant": "primary",
    "size": "large",
    "fullWidth": true,
    "icon": "check",
    "loading": false
  },
  "events": {
    "onClick": "submit-form"
  }
}
```

**Variants**:

- `primary`: Primary action button
- `secondary`: Secondary action button
- `outline`: Outlined button
- `ghost`: Transparent button
- `danger`: Destructive action button

**Sizes**:

- `small`: Compact button
- `medium`: Default size
- `large`: Large button

#### Tabs

```json
{
  "id": "settings-tabs",
  "type": "tabs",
  "properties": {
    "tabs": [
      { "id": "profile", "label": "Profile", "icon": "user" },
      { "id": "security", "label": "Security", "icon": "lock" },
      { "id": "billing", "label": "Billing", "icon": "credit-card" }
    ],
    "defaultTab": "profile"
  },
  "children": [
    // Tab content components
  ]
}
```

#### Accordion

```json
{
  "id": "faq-accordion",
  "type": "accordion",
  "properties": {
    "items": [
      {
        "id": "item-1",
        "title": "What is this?",
        "content": "This is an accordion item"
      }
    ],
    "allowMultiple": false
  }
}
```

### Chart Components

#### Chart

```json
{
  "id": "revenue-chart",
  "type": "chart",
  "binding": "revenueData",
  "properties": {
    "chartType": "line",
    "xAxis": "date",
    "yAxis": "amount",
    "smooth": true,
    "showGrid": true,
    "showTooltip": true,
    "colors": ["#3b82f6", "#10b981"]
  }
}
```

**Chart Types**:

- `line`: Line chart
- `bar`: Bar chart
- `pie`: Pie chart
- `doughnut`: Doughnut chart
- `area`: Area chart
- `scatter`: Scatter plot

## Data Binding Patterns

### Simple Binding

Bind a component to a single data model field:

```json
{
  "id": "email-input",
  "type": "text-input",
  "binding": "email"
}
```

### Nested Binding

Bind to nested object properties:

```json
{
  "id": "street-input",
  "type": "text-input",
  "binding": "address.street"
}
```

### Array Binding

Bind to array items:

```json
{
  "id": "first-item",
  "type": "text-input",
  "binding": "items[0].name"
}
```

### Expression Binding

Use expressions for dynamic values:

```json
{
  "id": "full-name",
  "type": "label",
  "properties": {
    "text": "${firstName} ${lastName}"
  }
}
```

### Conditional Binding

Show/hide components based on conditions:

```json
{
  "id": "premium-features",
  "type": "container",
  "visibility": {
    "condition": "${subscription.plan === 'premium'}",
    "default": false
  }
}
```

### Two-Way Binding

Components with `binding` property automatically support two-way data binding:

1. **User Input → Data Model**: When user changes input, data model updates
2. **Data Model → UI**: When data model changes, UI updates

## Validation Patterns

### Field-Level Validation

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
        "type": "custom",
        "expression": "!email.includes('temp')",
        "message": "Temporary emails not allowed"
      }
    ]
  }
}
```

### Form-Level Validation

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

### Validation Rule Types

- `required`: Field must have a value
- `pattern`: Must match regex pattern
- `min`: Minimum numeric value
- `max`: Maximum numeric value
- `minLength`: Minimum string length
- `maxLength`: Maximum string length
- `email`: Valid email format
- `url`: Valid URL format
- `custom`: Custom expression

## Event Handling

### Component Events

```json
{
  "id": "search-input",
  "type": "text-input",
  "events": {
    "onInput": "debounced-search",
    "onFocus": "track-focus",
    "onBlur": "validate-field"
  }
}
```

### Common Events

- `onClick`: Button/element clicked
- `onChange`: Value changed
- `onInput`: Input value changing (real-time)
- `onFocus`: Element focused
- `onBlur`: Element lost focus
- `onSubmit`: Form submitted

### Action Types

```json
{
  "actions": [
    {
      "id": "submit-form",
      "type": "api-call",
      "properties": {
        "method": "POST",
        "url": "/api/users",
        "body": "${formData}"
      }
    },
    {
      "id": "navigate-home",
      "type": "navigate",
      "properties": {
        "url": "/home"
      }
    },
    {
      "id": "reset-form",
      "type": "reset"
    },
    {
      "id": "custom-action",
      "type": "custom",
      "properties": {
        "handler": "myCustomHandler"
      }
    }
  ]
}
```

## Styling Patterns

### Component-Level Styling

```json
{
  "id": "title",
  "type": "heading",
  "styling": {
    "className": "page-title",
    "style": {
      "color": "#1a1a1a",
      "fontSize": "32px",
      "fontWeight": "600",
      "marginBottom": "24px"
    }
  }
}
```

### Composition-Level Styling

```json
{
  "styling": {
    "theme": "default",
    "customStyles": {
      "primary-button": "background: #3b82f6; color: white; padding: 12px 24px;",
      "card": "background: white; border-radius: 8px; box-shadow: 0 1px 3px rgba(0,0,0,0.1);"
    }
  }
}
```

### Responsive Styling

```json
{
  "styling": {
    "style": {
      "width": "100%",
      "@media (min-width: 768px)": {
        "width": "50%"
      }
    }
  }
}
```

## Best Practices

### Component Organization

1. **Group Related Components**: Use containers to group related fields
2. **Consistent Naming**: Use descriptive, kebab-case IDs
3. **Logical Order**: Arrange components in logical flow
4. **Visual Hierarchy**: Use headings and dividers to create sections

### Data Binding

1. **Define Data Model First**: Always define the data model before components
2. **Use Nested Objects**: Group related fields in nested objects
3. **Validate Early**: Add validation rules to data model
4. **Type Safety**: Specify correct types for all fields

### Validation

1. **Client-Side First**: Validate on client before API calls
2. **Clear Messages**: Provide helpful error messages
3. **Real-Time Feedback**: Validate as user types when appropriate
4. **Server Validation**: Always validate on server as well

### Performance

1. **Lazy Loading**: Load large lists/tables on demand
2. **Debounce Input**: Debounce search and filter inputs
3. **Virtual Scrolling**: Use virtual scrolling for long lists
4. **Optimize Re-renders**: Minimize unnecessary component updates

### Accessibility

1. **Labels**: Always provide labels for inputs
2. **ARIA Attributes**: Use appropriate ARIA attributes
3. **Keyboard Navigation**: Ensure keyboard accessibility
4. **Focus Management**: Manage focus appropriately
5. **Error Announcements**: Announce validation errors to screen readers

## Related Documentation

- [UI Composition Schema](./ui-composition-schema.json)
- [Example Compositions](./examples/)
- [Validation Guide](./validation/)
- [Code Generation](./codegen/)
