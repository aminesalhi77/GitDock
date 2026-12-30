// Startup intro timeline. Pure data + interpolation so it can be checked without a DOM.
//
// Units: layer poses are in mark units (the 1024 px harbor mark). x and y are offsets
// from the rest position as a fraction of the mark size, expressed in 1024ths; r is
// degrees; o is opacity. Every animated layer ends at rest (0, 0, 0deg, opacity 1),
// so the last scene is the untouched mark.

export const INTRO_MS = 9000;
// The mark shrinks into the sidebar slot and the backdrop fades out in this window.
export const FINAL_START_MS = 8200;
export const FINAL_MS = 800;
export const MARK_UNITS = 1024;

/** [time ms, x, y, rotation deg, opacity] */
export type Key = readonly [number, number, number, number, number];
export type Pose = { x: number; y: number; r: number; o: number };

export const LAYER_KEYS: Record<string, readonly Key[]> = {
  // Crane, conveyor, and rollers slide in from the left and fade up.
  dock: [
    [0, -140, 0, 0, 0],
    [1000, 0, 0, 0, 1],
  ],
  // The cat walks in from the left edge of the tile.
  cat: [
    [0, -520, 0, 0, 0],
    [400, -470, 0, 0, 1],
    [650, -400, -16, 0, 1],
    [900, -330, 0, 0, 1],
    [1150, -260, -16, 0, 1],
    [1400, -190, 0, 0, 1],
    [1650, -120, -16, 0, 1],
    [1900, -50, 0, 0, 1],
    [2150, 0, 0, 0, 1],
    // The cat manages the harbor: two short hops.
    [3500, 0, 0, 0, 1],
    [3650, 0, -60, 0, 1],
    [3800, 0, 0, 0, 1],
    [3950, 0, -40, 0, 1],
    [4100, 0, 0, 0, 1],
  ],
  // The box rides the conveyor to the cat's hand.
  carry: [
    [900, -330, 0, 0, 0],
    [1100, -330, 0, 0, 1],
    [2150, 0, 0, 0, 1],
  ],
  // The hanging container is lowered by the crane, then sways.
  hanging: [
    [1000, 0, -330, 0, 0],
    [1600, 0, -330, 0, 1],
    [2600, 0, 0, 0, 1],
    [5000, 0, 0, 0, 1],
    [5350, 0, 0, -4, 1],
    [5700, 0, 0, 4, 1],
    [6050, 0, 0, 0, 1],
  ],
  // The ship swims in from the right edge, then bobs in the water.
  ship: [
    [2600, 620, 0, 0, 1],
    [3800, 0, 0, 0, 1],
    [4600, 0, -6, 0.6, 1],
    [5400, 0, 6, -0.6, 1],
    [6200, 0, -6, 0.6, 1],
    [7000, 0, 0, 0, 1],
  ],
  // The top container drops onto the stack (relative to the ship).
  stacktop: [
    [5300, 0, -380, 0, 0],
    [5550, 0, -380, 0, 1],
    [6300, 0, 0, 0, 1],
  ],
};

export function easeInOutCubic(p: number): number {
  const c = Math.min(1, Math.max(0, p));
  return c < 0.5 ? 4 * c * c * c : 1 - Math.pow(-2 * c + 2, 3) / 2;
}

function toPose(k: Key): Pose {
  return { x: k[1], y: k[2], r: k[3], o: k[4] };
}

/** Pose for one animated layer at time t (ms). Holds the first/last pose outside the keys. */
export function poseAt(keys: readonly Key[], t: number): Pose {
  if (t <= keys[0][0]) return toPose(keys[0]);
  for (let i = 1; i < keys.length; i++) {
    const a = keys[i - 1];
    const b = keys[i];
    if (t <= b[0]) {
      const e = easeInOutCubic((t - a[0]) / (b[0] - a[0]));
      return {
        x: a[1] + (b[1] - a[1]) * e,
        y: a[2] + (b[2] - a[2]) * e,
        r: a[3] + (b[3] - a[3]) * e,
        o: a[4] + (b[4] - a[4]) * e,
      };
    }
  }
  return toPose(keys[keys.length - 1]);
}

/** Progress of the final shrink-into-sidebar phase, 0 before it starts, 1 at the end. */
export function finalProgress(t: number): number {
  return easeInOutCubic((t - FINAL_START_MS) / FINAL_MS);
}
