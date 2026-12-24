import { invoke, SeelenCommand } from "@seelen-ui/lib";
import type { CustomShortcut } from "@seelen-ui/lib/types";
import { open } from "@tauri-apps/plugin-dialog";
import { Button, Input, Tooltip } from "antd";
import Compact from "antd/es/space/Compact";
import { Icon } from "libs/ui/react/components/Icon/index.tsx";
import { useTranslation } from "react-i18next";

import { settings } from "../../state/mod";
import { SettingsGroup, SettingsOption, SettingsSubGroup } from "../../components/SettingsBox/index.tsx";
import {
  addCustomShortcut,
  isLink,
  removeCustomShortcut,
  shortcutsError,
  updateCustomShortcut,
} from "./application.ts";

/** Shortcuts made by the user, each one opens a program, file or folder. */
export function CustomShortcuts() {
  const { t } = useTranslation();

  return (
    <>
      <SettingsGroup>
        <SettingsOption
          label={t("shortcuts.custom.title")}
          description={t("shortcuts.custom.description")}
          action={
            <Button type="primary" onClick={addCustomShortcut}>
              {t("shortcuts.custom.add")}
            </Button>
          }
        />
      </SettingsGroup>

      {settings.value.shortcuts.custom.map((shortcut) => (
        <CustomShortcutEditor key={shortcut.id} shortcut={shortcut} />
      ))}
    </>
  );
}

function CustomShortcutEditor({ shortcut }: { shortcut: CustomShortcut }) {
  const { id, name, keys, program, args } = shortcut;
  const { t } = useTranslation();

  const hasConflict = shortcutsError.value.has(id);
  const hasLink = isLink(program);

  async function onPickProgram() {
    const file = await open({ multiple: false, title: t("shortcuts.custom.program") });
    if (file) {
      updateCustomShortcut(id, { program: file });
    }
  }

  async function onRecordKeys() {
    const recorded = await invoke(SeelenCommand.RequestToUserInputShortcut);
    if (recorded && recorded.length >= 2) {
      updateCustomShortcut(id, { keys: recorded });
    }
  }

  return (
    <SettingsGroup>
      <SettingsSubGroup label={name || t("shortcuts.custom.unnamed")}>
        <SettingsOption
          label={t("shortcuts.custom.name")}
          action={
            <Input
              value={name}
              onChange={(e) => updateCustomShortcut(id, { name: e.currentTarget.value })}
            />
          }
        />
        <SettingsOption
          label={t("shortcuts.custom.program")}
          description={hasLink ? t("shortcuts.custom.no_links") : undefined}
          action={
            <Compact>
              <Input
                value={program}
                status={hasLink ? "error" : undefined}
                placeholder="notepad.exe"
                onChange={(e) => updateCustomShortcut(id, { program: e.currentTarget.value })}
              />
              <Button onClick={onPickProgram}>
                <Icon iconName="IoFolderOpenOutline" />
              </Button>
            </Compact>
          }
        />
        <SettingsOption
          label={t("shortcuts.custom.args")}
          tip={t("shortcuts.custom.args_tip")}
          action={
            <Input
              value={args}
              onChange={(e) => updateCustomShortcut(id, { args: e.currentTarget.value })}
            />
          }
        />
        <SettingsOption
          label={t("shortcuts.custom.keys")}
          action={
            <Compact>
              <Tooltip title={hasConflict ? t("shortcuts.duplicate_error") : undefined} placement="left">
                <Input value={keys.join(" + ")} status={hasConflict ? "error" : undefined} readOnly />
              </Tooltip>
              <Button type="primary" onClick={onRecordKeys}>
                <Icon iconName="IoPencilOutline" />
              </Button>
            </Compact>
          }
        />
        <SettingsOption
          label={t("shortcuts.custom.remove")}
          action={
            <Button danger onClick={() => removeCustomShortcut(id)}>
              <Icon iconName="IoTrash" />
            </Button>
          }
        />
      </SettingsSubGroup>
    </SettingsGroup>
  );
}
