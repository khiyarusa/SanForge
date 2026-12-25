/** Formats a GTA world coordinate for the inspector (LTR, 2 decimals). */
export function formatCoord(n: number): string {
  if (!Number.isFinite(n)) return '—';
  return n.toFixed(2);
}

/** Persian digit formatting for counts shown in the UI. */
export function formatCount(n: number): string {
  return new Intl.NumberFormat('fa-IR').format(Math.round(n));
}
