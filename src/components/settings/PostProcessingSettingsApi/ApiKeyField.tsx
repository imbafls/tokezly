import React, { useState } from "react";
import { Input } from "../../ui/Input";

interface ApiKeyFieldProps {
  value: string;
  onBlur: (value: string) => void;
  disabled: boolean;
  placeholder?: string;
  hasExistingValue?: boolean;
  clearLabel?: string;
  className?: string;
}

export const ApiKeyField: React.FC<ApiKeyFieldProps> = React.memo(
  ({
    value,
    onBlur,
    disabled,
    placeholder,
    hasExistingValue = false,
    clearLabel,
    className = "",
  }) => {
    const [localValue, setLocalValue] = useState(value);
    const [dirty, setDirty] = useState(false);

    // Sync with prop changes
    React.useEffect(() => {
      setLocalValue(value);
      setDirty(false);
    }, [value]);

    return (
      <>
        <Input
          type="password"
          value={localValue}
          onChange={(event) => {
            setLocalValue(event.target.value);
            setDirty(true);
          }}
          onBlur={() => {
            if (dirty) onBlur(localValue);
          }}
          placeholder={
            hasExistingValue ? "••••••••••••••••" : placeholder
          }
          variant="compact"
          disabled={disabled}
          className={`flex-1 min-w-[320px] ${className}`}
        />
        {hasExistingValue && clearLabel && (
          <button
            type="button"
            onClick={() => {
              setLocalValue("");
              setDirty(false);
              onBlur("");
            }}
            disabled={disabled}
            className="text-xs text-text-3 hover:text-text-1 transition-colors"
          >
            {clearLabel}
          </button>
        )}
      </>
    );
  },
);

ApiKeyField.displayName = "ApiKeyField";
