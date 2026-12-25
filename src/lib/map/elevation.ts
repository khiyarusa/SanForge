// Terrain elevation + land mask sampling from the extracted public datasets.
// Same math as Rust `mapdata::height_at` / `mapdata::is_land` so the 3D view,
// ground snap and server-side validation agree.

export const HF_SIZE = 512;
export const HF_MIN = -3000;
export const HF_MAX = 3000;
export const LANDMASK_SIZE = 256;

export class TerrainField {
  private hf: Uint16Array;
  private mask: Uint8Array;

  constructor(heightfieldBytes: Uint8Array, landmaskBytes: Uint8Array) {
    // Data files are little-endian uint16 centimetres (x86/ARM browsers are LE).
    this.hf = new Uint16Array(
      heightfieldBytes.buffer.slice(
        heightfieldBytes.byteOffset,
        heightfieldBytes.byteOffset + heightfieldBytes.byteLength,
      ),
    );
    this.mask = landmaskBytes;
  }

  private hfValue(ix: number, iy: number): number {
    return this.hf[iy * HF_SIZE + ix] / 100;
  }

  /** Bilinear raw height in metres (MapAndreas heights, ocean floor included). */
  heightAt(x: number, y: number): number {
    if (!Number.isFinite(x) || !Number.isFinite(y)) return 0;
    if (x < HF_MIN || x > HF_MAX || y < HF_MIN || y > HF_MAX) return 0;
    const fx = ((x - HF_MIN) / (HF_MAX - HF_MIN)) * (HF_SIZE - 1);
    const fy = ((y - HF_MIN) / (HF_MAX - HF_MIN)) * (HF_SIZE - 1);
    const x0 = Math.min(HF_SIZE - 1, Math.max(0, Math.floor(fx)));
    const y0 = Math.min(HF_SIZE - 1, Math.max(0, Math.floor(fy)));
    const x1 = Math.min(HF_SIZE - 1, x0 + 1);
    const y1 = Math.min(HF_SIZE - 1, y0 + 1);
    const tx = fx - x0;
    const ty = fy - y0;
    const h00 = this.hfValue(x0, y0);
    const h10 = this.hfValue(x1, y0);
    const h01 = this.hfValue(x0, y1);
    const h11 = this.hfValue(x1, y1);
    const top = h00 + (h10 - h00) * tx;
    const bottom = h01 + (h11 - h01) * tx;
    return top + (bottom - top) * ty;
  }

  landAt(x: number, y: number): boolean {
    if (!Number.isFinite(x) || !Number.isFinite(y)) return false;
    if (x < HF_MIN || x > HF_MAX || y < HF_MIN || y > HF_MAX) return false;
    const ix = Math.min(
      LANDMASK_SIZE - 1,
      Math.max(0, Math.round(((x - HF_MIN) / (HF_MAX - HF_MIN)) * (LANDMASK_SIZE - 1))),
    );
    const iy = Math.min(
      LANDMASK_SIZE - 1,
      Math.max(0, Math.round(((y - HF_MIN) / (HF_MAX - HF_MIN)) * (LANDMASK_SIZE - 1))),
    );
    return this.mask[iy * LANDMASK_SIZE + ix] > 127;
  }

  /** Ground height for editor placement / snapping: land height or 0 on water. */
  groundAt(x: number, y: number): number {
    if (!this.landAt(x, y)) return 0;
    return Math.max(0, this.heightAt(x, y));
  }

  landPoints(): { x: number; y: number }[] {
    const pts: { x: number; y: number }[] = [];
    for (let iy = 0; iy < LANDMASK_SIZE; iy += 1) {
      for (let ix = 0; ix < LANDMASK_SIZE; ix += 1) {
        if (this.mask[iy * LANDMASK_SIZE + ix] > 127) {
          pts.push({
            x: HF_MIN + (ix / (LANDMASK_SIZE - 1)) * (HF_MAX - HF_MIN),
            y: HF_MIN + (iy / (LANDMASK_SIZE - 1)) * (HF_MAX - HF_MIN),
          });
        }
      }
    }
    return pts;
  }
}
