// Small drawings made of blocks, the same language as the picture on the start page. Drawn while building, so no script.
const SHADES = {
  yellow: ["#ffee5c", "#b8a935", "#7d7224"], green: ["#86f7b5", "#2f8a5c", "#1c5238"], blue: ["#83ddff", "#2f7d99", "#1d4c5e"],
  violet: ["#a993ff", "#5c48b0", "#3a2d70"], red: ["#ff6a5c", "#c2362a", "#7e2118"], white: ["#f2f2f5", "#a9a9b4", "#73737f"],
  dim: ["#24242c", "#15151b", "#0d0d11"],
};
/** A block at x and y on the floor, z above it, so many units high. */
export type Block = [x: number, y: number, color: keyof typeof SHADES, height?: number, z?: number];

export function iso(blocks: Block[], size = 20) {
  const s = size, q = s * 0.55;
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  const body = [...blocks]
    .sort((a, b) => a[0] + a[1] - (b[0] + b[1]) || (a[4] ?? 0) - (b[4] ?? 0))
    .map(([bx, by, color, height = 1, z = 0]) => {
      const x = (bx - by) * s, h = height * s, y = (bx + by) * q - z * s - h;
      minX = Math.min(minX, x - s); maxX = Math.max(maxX, x + s); minY = Math.min(minY, y - q); maxY = Math.max(maxY, y + q + h);
      const [top, left, right] = SHADES[color];
      const edge = color === "dim" ? "#3a3a46" : "#000";
      const face = (d: string, fill: string) => `<path d="${d}" fill="${fill}" stroke="${edge}" stroke-width="1"/>`;
      return face(`M${x - s} ${y}L${x} ${y + q}v${h}L${x - s} ${y + h}z`, left) + face(`M${x + s} ${y}L${x} ${y + q}v${h}L${x + s} ${y + h}z`, right) +
        face(`M${x} ${y - q}L${x + s} ${y}L${x} ${y + q}L${x - s} ${y}z`, top);
    })
    .join("");
  return { viewBox: `${minX - 2} ${minY - 2} ${maxX - minX + 4} ${maxY - minY + 4}`, body };
}

/** A square floor of blocks; `pick` says what each one looks like. */
export const floor = (n: number, pick: (x: number, y: number) => Block) => Array.from({ length: n * n }, (_, i) => pick(i % n, Math.floor(i / n)));
