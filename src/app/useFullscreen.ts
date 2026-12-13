import { useEffect, useState } from "react";
import { commands, events } from "../platform/tauri/bindings";
import { IS_TAURI } from "../platform/tauri/ipc";

/** Whether the window is full screen. macOS hides the traffic lights then,
 * so the toolbar can use the room they leave. */
export function useFullscreen(): boolean {
  const [fullscreen, setFullscreen] = useState(false);
  useEffect(() => {
    if (!IS_TAURI) return;
    let live = true;
    // A change that arrives before the first answer wins over it.
    let changed = false;
    void commands.windowIsFullscreen().then((is) => {
      if (live && !changed) setFullscreen(is);
    });
    const unlisten = events.fullscreenEvent.listen((e) => {
      changed = true;
      setFullscreen(e.payload);
    });
    return () => {
      live = false;
      void unlisten.then((fn) => fn());
    };
  }, []);
  return fullscreen;
}
