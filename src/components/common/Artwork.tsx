import { Disc3 } from "lucide-react";
import { useEffect, useState } from "react";
import { ipc } from "../../services/ipc";

const cache = new Map<string, Promise<string | null>>();

function load(key: string) {
  let found = cache.get(key);
  if (!found) {
    // A picture that cannot be read simply shows the placeholder.
    found = ipc.artwork(key).catch(() => null);
    cache.set(key, found);
  }
  return found;
}

export function Artwork({ artworkKey, size }: { artworkKey: string | null; size: number }) {
  const [image, setImage] = useState<{ key: string; url: string | null } | null>(null);

  useEffect(() => {
    if (!artworkKey) return;
    let current = true;
    void load(artworkKey).then((url) => { if (current) setImage({ key: artworkKey, url }); });
    return () => { current = false; };
  }, [artworkKey]);

  const url = image?.key === artworkKey ? image.url : null;
  return (
    <div
      role="img"
      aria-label={url ? "Artwork" : "No artwork"}
      className="flex shrink-0 items-center justify-center overflow-hidden border border-line bg-window text-disabled"
      style={{ width: size, height: size }}
    >
      {url ? (
        <img src={url} alt="" className="size-full object-cover" />
      ) : (
        <Disc3 size={size * 0.45} strokeWidth={1.25} aria-hidden />
      )}
    </div>
  );
}
