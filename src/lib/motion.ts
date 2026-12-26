// Small helpers for cheap, repeated-only animation cues (stage 66).
// Motion is transform/opacity only and entirely disabled by the reduced-motion
// media query in app.css. Keeping the stagger math pure makes it testable.

export const STAGGER_STEP_MS = 30;
export const STAGGER_MAX_INDEX = 8;

export function clampStaggerIndex(index: number, max = STAGGER_MAX_INDEX): number {
  if (!Number.isFinite(index) || index <= 0) return 0;
  return Math.min(Math.floor(index), max);
}

export function staggerDelayMs(index: number, stepMs = STAGGER_STEP_MS, maxIndex = STAGGER_MAX_INDEX): number {
  return clampStaggerIndex(index, maxIndex) * Math.max(0, stepMs);
}

export function staggerStyle(index: number, stepMs = STAGGER_STEP_MS, maxIndex = STAGGER_MAX_INDEX): string {
  const clamped = clampStaggerIndex(index, maxIndex);
  return `--i:${clamped};animation-delay:${staggerDelayMs(index, stepMs, maxIndex)}ms`;
}
