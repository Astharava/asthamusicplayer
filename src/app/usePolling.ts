import { useEffect, useRef } from "react";

/** Runs `work` now and again `interval` ms after each run ends. */
export function usePolling(work: () => Promise<void>, interval: number) {
  const latest = useRef(work);
  useEffect(() => { latest.current = work; });

  useEffect(() => {
    let timer: number | undefined;
    let stopped = false;
    const run = async () => {
      await latest.current();
      if (!stopped) timer = window.setTimeout(() => void run(), interval);
    };
    void run();
    return () => {
      stopped = true;
      window.clearTimeout(timer);
    };
  }, [interval]);
}
