import type {
  CustomShortcut,
  GenericWidgetSettings,
  ResourceText,
  SluShortcutsSettings,
  Widget,
  WidgetShortcutDeclaration,
} from "@seelen-ui/lib/types";
import { computed } from "@preact/signals";
import { settings } from "../../state/mod";
import { lazySignal } from "libs/ui/react/utils/LazySignal";
import { invoke, SeelenCommand } from "@seelen-ui/lib";
import type { WidgetId } from "@seelen-ui/lib/types";
import { cloneDeep } from "lodash";
import { widgets } from "../../state/resources";

export const systemShortcuts = lazySignal(() => invoke(SeelenCommand.StateGetSystemShortcuts));
await systemShortcuts.init();

// ─── Types ───────────────────────────────────────────────────────────────────

/** A shortcut as shown in the settings UI — declaration merged with current effective keys. */
export interface ShortcutEntry {
  id: string;
  label: ResourceText | string;
  keys: string[];
  defaultKeys: string[];
  readonly: boolean;
  /** Widget ID if widget-owned, null if system-level. */
  widgetId: WidgetId | null;
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

function getWidgetShortcutsOverrides(widgetId: WidgetId): Record<string, string[]> {
  const byWidget = settings.value.byWidget;
  return byWidget[widgetId]?.$shortcuts ?? {};
}

function widgetShortcutToEntry(decl: WidgetShortcutDeclaration, widgetId: WidgetId): ShortcutEntry {
  const overrides = getWidgetShortcutsOverrides(widgetId);

  return {
    id: decl.id,
    label: decl.label,
    keys: overrides[decl.id] ?? decl.defaultKeys,
    defaultKeys: decl.defaultKeys,
    readonly: decl.readonly,
    widgetId,
  };
}

// ─── Public API ──────────────────────────────────────────────────────────────

export function getShortcutsConfig(): SluShortcutsSettings {
  return settings.value.shortcuts;
}

export function setShortcutsEnabled(enabled: boolean) {
  settings.value = { ...settings.value, shortcuts: { ...settings.value.shortcuts, enabled } };
}

export function updateShortcut(entry: ShortcutEntry, keys: string[]) {
  if (entry.widgetId) {
    const byWidget = settings.value.byWidget;

    const widgetUserConfig: GenericWidgetSettings = byWidget[entry.widgetId] || {
      // we can safestly assume the widget is enabled as otherwise it wouldn't be here
      enabled: true,
    };

    settings.value = {
      ...settings.value,
      byWidget: {
        ...settings.value.byWidget,
        [entry.widgetId]: {
          ...widgetUserConfig,
          $shortcuts: { ...getWidgetShortcutsOverrides(entry.widgetId), [entry.id]: keys },
        },
      } as typeof settings.value.byWidget,
    };
    return;
  }

  settings.value = {
    ...settings.value,
    shortcuts: {
      ...settings.value.shortcuts,
      shortcuts: { ...settings.value.shortcuts.shortcuts, [entry.id]: keys },
    },
  };
}

function setCustomShortcuts(custom: CustomShortcut[]) {
  settings.value = { ...settings.value, shortcuts: { ...settings.value.shortcuts, custom } };
}

export function addCustomShortcut() {
  setCustomShortcuts([
    ...settings.value.shortcuts.custom,
    { id: crypto.randomUUID(), name: "", keys: [], program: "", args: "" },
  ]);
}

export function updateCustomShortcut(id: string, changes: Partial<Omit<CustomShortcut, "id">>) {
  setCustomShortcuts(
    settings.value.shortcuts.custom.map((it) => (it.id === id ? { ...it, ...changes } : it)),
  );
}

export function removeCustomShortcut(id: string) {
  setCustomShortcuts(settings.value.shortcuts.custom.filter((it) => it.id !== id));
}

/** Same rule as `CustomShortcut::is_launchable`: links are not programs. */
export function isLink(program: string): boolean {
  const value = program.trim();
  return /^[^:]{2,}:/.test(value) || value.toLowerCase().endsWith(".url");
}

/** Goes back to the default keys. The shortcuts made by the user are kept. */
export function resetShortcuts() {
  const byWidget = cloneDeep(settings.value.byWidget);
  for (const value of Object.values(byWidget)) {
    value!.$shortcuts = null;
  }

  settings.value = {
    ...settings.value,
    shortcuts: { ...settings.value.shortcuts, shortcuts: {} },
    byWidget: { ...settings.value.byWidget, ...byWidget },
  };
}

// ─── Grouped entries for the UI ──────────────────────────────────────────────

export interface ShortcutGroups {
  byWidget: Map<WidgetId, { widget: Widget; entries: ShortcutEntry[] }>;
  system: {
    vdMain: ShortcutEntry[];
    vdSwitch: ShortcutEntry[];
    vdMove: ShortcutEntry[];
    vdSend: ShortcutEntry[];
    launch: ShortcutEntry[];
    audio: ShortcutEntry[];
    misc: ShortcutEntry[];
  };
}

export const shortcutGroups = computed((): ShortcutGroups => {
  const byWidget = new Map<WidgetId, { widget: Widget; entries: ShortcutEntry[] }>();

  for (const widget of widgets.value) {
    if (!widget.shortcuts.length) continue;
    const entries = widget.shortcuts.map((decl) => widgetShortcutToEntry(decl, widget.id));
    byWidget.set(widget.id, { widget, entries });
  }

  const systemOverrides = settings.value.shortcuts.shortcuts;
  const systemEntries = systemShortcuts.value.map(
    (d): ShortcutEntry => ({
      id: d.id,
      label: d.label,
      keys: systemOverrides[d.id] ?? d.defaultKeys,
      defaultKeys: d.defaultKeys,
      readonly: d.readonly,
      widgetId: null,
    }),
  );

  const vdMainIds = [
    "vd-create-workspace",
    "vd-create-workspace-row",
    "vd-destroy-workspace",
  ];

  const system: ShortcutGroups["system"] = {
    vdMain: systemEntries.filter((e) => vdMainIds.includes(e.id)),
    vdSwitch: systemEntries.filter((e) => e.id.startsWith("vd-switch-to-")),
    vdSend: systemEntries.filter((e) => e.id.startsWith("vd-send-to-")),
    vdMove: systemEntries.filter((e) => e.id.startsWith("vd-move-to-")),
    launch: systemEntries.filter((e) => e.id.startsWith("launch-")),
    audio: systemEntries.filter((e) => e.id.startsWith("audio-")),
    misc: systemEntries.filter(
      (e) =>
        !vdMainIds.includes(e.id) &&
        !e.id.startsWith("vd-switch-to-") &&
        !e.id.startsWith("vd-move-to-") &&
        !e.id.startsWith("vd-send-to-") &&
        !e.id.startsWith("launch-") &&
        !e.id.startsWith("audio-") &&
        !e.id.startsWith("weg-launch-"),
    ),
  };

  return { byWidget, system };
});

export const shortcutsError = computed(() => {
  const errors = new Set<string>();
  const seen = new Map<string, string>();

  const groups = shortcutGroups.value;
  const allEntries = [
    ...Array.from(groups.byWidget.values()).flatMap((g) => g.entries),
    ...Object.values(groups.system).flat(),
    ...settings.value.shortcuts.custom,
  ];

  for (const entry of allEntries) {
    if (entry.keys.length === 0) continue;

    const key = entry.keys.join("+").toLowerCase();
    if (seen.has(key)) {
      errors.add(seen.get(key)!);
      errors.add(entry.id);
    } else {
      seen.set(key, entry.id);
    }
  }

  return errors;
});
