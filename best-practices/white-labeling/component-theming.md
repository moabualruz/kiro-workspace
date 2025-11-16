# Component Theming Patterns

## Overview

Component theming enables individual UI components to adapt to different themes while maintaining consistency. This guide covers patterns for implementing themeable components across web and mobile platforms.

## Theming Strategies

### 1. Props-Based Theming

Pass theme values as component props:

```typescript
// React example
interface ButtonProps {
  variant?: 'primary' | 'secondary' | 'error';
  size?: 'sm' | 'md' | 'lg';
  theme?: ThemeVariant;
}

const Button: React.FC<ButtonProps> = ({
  variant = 'primary',
  size = 'md',
  theme = 'light',
  children,
}) => {
  const colors = getThemeColors(theme);
  const styles = getButtonStyles(variant, size, colors);

  return <button style={styles}>{children}</button>;
};
```

### 2. Context-Based Theming

Use React Context to provide theme globally:

```typescript
// React Context example
interface ThemeContextType {
  theme: Theme;
  setTheme: (theme: Theme) => void;
}

const ThemeContext = React.createContext<ThemeContextType | undefined>(undefined);

export const ThemeProvider: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => {
  const [theme, setTheme] = React.useState<Theme>(defaultTheme);

  return (
    <ThemeContext.Provider value={{ theme, setTheme }}>
      {children}
    </ThemeContext.Provider>
  );
};

export const useTheme = () => {
  const context = React.useContext(ThemeContext);
  if (!context) {
    throw new Error('useTheme must be used within ThemeProvider');
  }
  return context;
};

// Usage in component
const Button: React.FC<ButtonProps> = ({ children }) => {
  const { theme } = useTheme();
  const styles = getButtonStyles(theme);

  return <button style={styles}>{children}</button>;
};
```

### 3. CSS-in-JS Theming

Use CSS-in-JS libraries for dynamic theming:

```typescript
// Styled Components example
import styled from 'styled-components';

const ButtonStyled = styled.button<{ variant: string }>`
  background-color: ${(props) => props.theme.colors[props.variant]};
  color: ${(props) => props.theme.colors.text};
  padding: ${(props) => props.theme.spacing.md};
  border-radius: ${(props) => props.theme.borderRadius.md};
  transition: background-color ${(props) => props.theme.transitions.base};

  &:hover {
    background-color: ${(props) => props.theme.colors[`${props.variant}-hover`]};
  }
`;

export const Button: React.FC<ButtonProps> = ({ variant = 'primary', children }) => (
  <ButtonStyled variant={variant}>{children}</ButtonStyled>
);
```

### 4. CSS Variables Theming

Use CSS custom properties for theming:

```typescript
// CSS Variables example
const Button: React.FC<ButtonProps> = ({ variant = 'primary', children }) => {
  const className = `button button--${variant}`;
  return <button className={className}>{children}</button>;
};
```

```css
/* styles.css */
.button {
  background-color: var(--color-primary);
  color: var(--color-text);
  padding: var(--spacing-md);
  border-radius: var(--border-radius-md);
  transition: background-color var(--transition-base);
}

.button:hover {
  background-color: var(--color-primary-hover);
}

.button--secondary {
  background-color: var(--color-secondary);
}

.button--secondary:hover {
  background-color: var(--color-secondary-hover);
}
```

## Component Theme Variants

### Color Variants

```typescript
interface ColorVariant {
  background: string;
  text: string;
  border: string;
  hover: string;
  active: string;
  disabled: string;
}

const colorVariants: Record<string, ColorVariant> = {
  primary: {
    background: 'var(--color-primary)',
    text: 'var(--color-text-on-primary)',
    border: 'var(--color-primary-border)',
    hover: 'var(--color-primary-hover)',
    active: 'var(--color-primary-active)',
    disabled: 'var(--color-primary-disabled)',
  },
  secondary: {
    background: 'var(--color-secondary)',
    text: 'var(--color-text-on-secondary)',
    border: 'var(--color-secondary-border)',
    hover: 'var(--color-secondary-hover)',
    active: 'var(--color-secondary-active)',
    disabled: 'var(--color-secondary-disabled)',
  },
};
```

### Size Variants

```typescript
interface SizeVariant {
  padding: string;
  fontSize: string;
  height: string;
  borderRadius: string;
}

const sizeVariants: Record<string, SizeVariant> = {
  sm: {
    padding: 'var(--spacing-sm) var(--spacing-md)',
    fontSize: 'var(--font-size-sm)',
    height: '32px',
    borderRadius: 'var(--border-radius-sm)',
  },
  md: {
    padding: 'var(--spacing-md) var(--spacing-lg)',
    fontSize: 'var(--font-size-base)',
    height: '40px',
    borderRadius: 'var(--border-radius-md)',
  },
  lg: {
    padding: 'var(--spacing-lg) var(--spacing-xl)',
    fontSize: 'var(--font-size-lg)',
    height: '48px',
    borderRadius: 'var(--border-radius-lg)',
  },
};
```

## State-Based Theming

### Component States

```typescript
enum ComponentState {
  DEFAULT = 'default',
  HOVER = 'hover',
  ACTIVE = 'active',
  FOCUS = 'focus',
  DISABLED = 'disabled',
  ERROR = 'error',
  SUCCESS = 'success',
}

interface StateTheme {
  background: string;
  text: string;
  border: string;
  shadow: string;
}

const stateThemes: Record<ComponentState, StateTheme> = {
  [ComponentState.DEFAULT]: {
    background: 'var(--color-surface)',
    text: 'var(--color-text)',
    border: 'var(--color-border)',
    shadow: 'var(--shadow-sm)',
  },
  [ComponentState.HOVER]: {
    background: 'var(--color-surface-hover)',
    text: 'var(--color-text)',
    border: 'var(--color-border-hover)',
    shadow: 'var(--shadow-md)',
  },
  [ComponentState.ACTIVE]: {
    background: 'var(--color-surface-active)',
    text: 'var(--color-text)',
    border: 'var(--color-border-active)',
    shadow: 'var(--shadow-lg)',
  },
  [ComponentState.FOCUS]: {
    background: 'var(--color-surface)',
    text: 'var(--color-text)',
    border: 'var(--color-primary)',
    shadow: '0 0 0 3px var(--color-primary-focus-ring)',
  },
  [ComponentState.DISABLED]: {
    background: 'var(--color-surface-disabled)',
    text: 'var(--color-text-disabled)',
    border: 'var(--color-border-disabled)',
    shadow: 'none',
  },
  [ComponentState.ERROR]: {
    background: 'var(--color-error-light)',
    text: 'var(--color-error)',
    border: 'var(--color-error)',
    shadow: 'var(--shadow-sm)',
  },
  [ComponentState.SUCCESS]: {
    background: 'var(--color-success-light)',
    text: 'var(--color-success)',
    border: 'var(--color-success)',
    shadow: 'var(--shadow-sm)',
  },
};
```

## Responsive Theming

### Breakpoint-Based Theming

```css
/* Mobile first */
:root {
  --component-padding: var(--spacing-sm);
  --component-font-size: var(--font-size-sm);
}

/* Tablet */
@media (min-width: 768px) {
  :root {
    --component-padding: var(--spacing-md);
    --component-font-size: var(--font-size-base);
  }
}

/* Desktop */
@media (min-width: 1024px) {
  :root {
    --component-padding: var(--spacing-lg);
    --component-font-size: var(--font-size-lg);
  }
}
```

### Responsive Component

```typescript
interface ResponsiveTheme {
  mobile: ComponentTheme;
  tablet: ComponentTheme;
  desktop: ComponentTheme;
}

const getResponsiveTheme = (theme: ResponsiveTheme): ComponentTheme => {
  const width = window.innerWidth;

  if (width < 768) return theme.mobile;
  if (width < 1024) return theme.tablet;
  return theme.desktop;
};
```

## Accessibility in Theming

### High Contrast Mode

```css
@media (prefers-contrast: more) {
  :root {
    --color-primary: #0000FF;
    --color-text: #000000;
    --color-background: #FFFFFF;
    --border-width: 2px;
  }
}
```

### Reduced Motion

```css
@media (prefers-reduced-motion: reduce) {
  :root {
    --transition-base: 0ms;
    --transition-slow: 0ms;
  }

  * {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
  }
}
```

### Color Blindness Support

```typescript
enum ColorBlindMode {
  NORMAL = 'normal',
  PROTANOPIA = 'protanopia', // Red-blind
  DEUTERANOPIA = 'deuteranopia', // Green-blind
  TRITANOPIA = 'tritanopia', // Blue-blind
}

const colorBlindPalettes: Record<ColorBlindMode, ColorPalette> = {
  [ColorBlindMode.NORMAL]: {
    primary: '#0066CC',
    secondary: '#FF6600',
    error: '#CC0000',
  },
  [ColorBlindMode.PROTANOPIA]: {
    primary: '#0066CC',
    secondary: '#FFCC00',
    error: '#CC0000',
  },
  [ColorBlindMode.DEUTERANOPIA]: {
    primary: '#0066CC',
    secondary: '#FFCC00',
    error: '#CC0000',
  },
  [ColorBlindMode.TRITANOPIA]: {
    primary: '#0066CC',
    secondary: '#FF0066',
    error: '#FFCC00',
  },
};
```

## Component Library Theming

### Storybook Integration

```typescript
// .storybook/preview.ts
import { ThemeProvider } from 'styled-components';
import { lightTheme, darkTheme } from '../src/themes';

export const decorators = [
  (Story, context) => {
    const theme = context.globals.theme === 'dark' ? darkTheme : lightTheme;

    return (
      <ThemeProvider theme={theme}>
        <Story />
      </ThemeProvider>
    );
  },
];

export const globalTypes = {
  theme: {
    name: 'Theme',
    description: 'Global theme for components',
    defaultValue: 'light',
    toolbar: {
      icon: 'circlehollow',
      items: [
        { value: 'light', title: 'Light' },
        { value: 'dark', title: 'Dark' },
      ],
    },
  },
};
```

### Component Story

```typescript
// Button.stories.tsx
import type { Meta, StoryObj } from '@storybook/react';
import { Button } from './Button';

const meta: Meta<typeof Button> = {
  component: Button,
  tags: ['autodocs'],
  argTypes: {
    variant: {
      control: 'select',
      options: ['primary', 'secondary', 'error'],
    },
    size: {
      control: 'select',
      options: ['sm', 'md', 'lg'],
    },
  },
};

export default meta;
type Story = StoryObj<typeof meta>;

export const Primary: Story = {
  args: {
    variant: 'primary',
    children: 'Click me',
  },
};

export const Secondary: Story = {
  args: {
    variant: 'secondary',
    children: 'Click me',
  },
};

export const AllVariants: Story = {
  render: () => (
    <div style={{ display: 'flex', gap: '1rem' }}>
      <Button variant="primary">Primary</Button>
      <Button variant="secondary">Secondary</Button>
      <Button variant="error">Error</Button>
    </div>
  ),
};
```

## Best Practices

1. **Consistency**: Use consistent naming and structure across components
2. **Flexibility**: Support multiple theming approaches
3. **Performance**: Minimize re-renders when theme changes
4. **Accessibility**: Ensure themes meet WCAG standards
5. **Documentation**: Document all theme variants and usage
6. **Testing**: Test components with different themes
7. **Fallbacks**: Provide sensible defaults
8. **Scalability**: Design for easy addition of new themes

## References

- [Material Design Component Theming](https://m3.material.io/foundations/design-tokens/overview)
- [Styled Components Theming](https://styled-components.com/docs/advanced#theming)
- [CSS-in-JS Theming Patterns](https://www.smashingmagazine.com/2020/07/css-in-js/)
- [Storybook Theming](https://storybook.js.org/docs/react/configure/theming)
