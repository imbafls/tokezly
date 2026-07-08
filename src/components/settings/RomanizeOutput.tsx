import React from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useSettings } from "../../hooks/useSettings";

interface RomanizeOutputProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const RomanizeOutput: React.FC<RomanizeOutputProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating } = useSettings();

    const romanizeOutput = getSetting("romanize_output") || false;

    return (
      <ToggleSwitch
        checked={romanizeOutput}
        onChange={(enabled) => updateSetting("romanize_output", enabled)}
        isUpdating={isUpdating("romanize_output")}
        label={t("settings.advanced.romanizeOutput.label")}
        description={t("settings.advanced.romanizeOutput.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
    );
  },
);
