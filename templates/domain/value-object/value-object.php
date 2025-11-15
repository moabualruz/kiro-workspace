<?php

declare(strict_types=1);

namespace App\Domain\ValueObject;

/**
 * {{ValueObjectName}} value object
 * 
 * Immutable value object representing {{valueObjectName}}.
 * Equality is based on value, not identity.
 */
final class {{ValueObjectName}}
{
    public function __construct(
        private readonly {{property1Type}} ${{property1}}
    ) {
        $this->validate();
    }

    /**
     * Validates the value object's invariants
     */
    private function validate(): void
    {
        if (empty($this->{{property1}})) {
            throw new \InvalidArgumentException('{{Property1}} cannot be empty');
        }
        // Add more validation rules here
    }

    /**
     * Gets the value
     */
    public function get{{Property1}}(): {{property1Type}}
    {
        return $this->{{property1}};
    }

    /**
     * Example method that returns a new instance with modified value
     */
    public function with{{Property1}}({{property1Type}} $new{{Property1}}): self
    {
        return new self($new{{Property1}});
    }

    /**
     * Equality is based on value
     */
    public function equals(self $other): bool
    {
        return $this->{{property1}} === $other->{{property1}};
    }

    public function __toString(): string
    {
        return (string) $this->{{property1}};
    }

    /**
     * Factory method for creating {{ValueObjectName}} from string
     */
    public static function from(string $value): self
    {
        return new self($value);
    }
}
