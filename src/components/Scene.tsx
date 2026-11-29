import { useMemo } from "react";

/** Deterministic blocky horizon: original art, no Mojang assets. */
function skyline(cols: number) {
  let h = 5;
  let seed = 7;
  const out: number[] = [];
  for (let i = 0; i < cols; i++) {
    seed = (seed * 1103515245 + 12345) & 0x7fffffff;
    const step = (seed % 3) - 1;
    h = Math.max(2, Math.min(9, h + step));
    out.push(h);
  }
  return out;
}

export default function Scene() {
  const heights = useMemo(() => skyline(48), []);
  const w = 40;
  return (
    <div className="scene" aria-hidden="true">
      <div className="sun" />
      <svg className="horizon" viewBox={`0 0 ${48 * w} 400`} preserveAspectRatio="xMidYMax slice">
        {heights.map((h, i) => (
          <rect key={i} x={i * w} y={400 - h * w} width={w + 1} height={h * w} />
        ))}
      </svg>
    </div>
  );
}
