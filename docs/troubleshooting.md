# Troubleshooting

## rustydesk closes every time it reopens your tabs

If opening a saved tab makes rustydesk close, you can open Home once without loading those tabs.

1. Press **Win+R**.
2. Enter `"%LOCALAPPDATA%\rustydesk\current\rustydesk.exe" --no-session` and press **Enter**.
   For a portable copy, use the path to its own `rustydesk.exe` in the quotes.
3. In Settings, search for **When rustydesk opens**. Choose **Open a new tab** to stop reopening the saved tabs at startup.

Closing this window leaves the saved tabs alone. If you keep **Continue where you left off**, the next normal start will
try them again. After an update or **Restart rustydesk**, the next normal start can also reopen the windows saved for that restart.

## An FPS overlay is drawn over rustydesk (RivaTuner, MSI Afterburner)

RivaTuner Statistics Server (RTSS) draws its overlay into every program that uses Direct3D, and rustydesk is one of them. You can
switch it off for rustydesk only; it keeps working in your games:

1. Open RivaTuner Statistics Server and press **Add** (the + at the bottom left).
2. Pick `rustydesk.exe` from `%LOCALAPPDATA%\rustydesk\current` (the portable copy: from its own `current` folder).
3. With that profile selected, set **Application detection level** to **None**.
4. Restart rustydesk, the Dock included.
