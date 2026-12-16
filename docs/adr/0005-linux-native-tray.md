# Use one native Linux tray item with fallback access

Ubuntu users need to see changing quotas and today's token count without opening a menu, but not every panel renders AppIndicator labels. Use one [StatusNotifierItem](../../src-tauri/src/linux_tray.rs) for the icon, text, and menu so supporting desktops can show the summary without a second tray icon. Keep the menu useful without text and the window recoverable from the taskbar when no tray is available.

The compact summary is not the full provider list. See the original [panel acceptance criteria](https://github.com/XiaoXie0627/TokenBar/issues/3) and [display settings](https://github.com/XiaoXie0627/TokenBar/issues/4).
