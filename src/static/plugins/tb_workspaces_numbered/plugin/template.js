const activeRow = workspaces.find((row) => row.some((w) => w.id === activeWorkspace));

if (!activeRow) {
  return null;
}

return Group({
  content: activeRow.map((w, idx) => {
    const isActive = w.id === activeWorkspace;

    return Button({
      tooltip: w.name || `Workspace ${idx + 1}`,
      content: idx + 1,
      style: {
        fontWeight: 600,
        height: "calc(var(--config-item-size) + 2px)",
        minWidth: "calc(var(--config-item-size) + 2px)",
        padding: "0 0.25rem",
        borderRadius: "calc(var(--config-item-size) * 0.3)",
        backgroundColor: isActive ? "var(--slu-std-ui-color)" : "transparent",
        color: isActive ? "var(--slu-std-ui-fg-color)" : "currentColor",
      },
      onClick: `invoke(SeelenCommand.SwitchWorkspace, { workspaceId: '${w.id}' })`,
    });
  }),
  style: {
    display: "flex",
    alignItems: "center",
    gap: "0.25rem",
    padding: "0 var(--item-padding)",
  },
});
