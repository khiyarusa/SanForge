// Weak-PC quality tiers and budgets (docs/09-performance-weak-pc.md).

export type QualityTier = 'low' | 'medium' | 'high';

export interface QualityConfig {
  terrainHighRes: number;
  terrainLowRes: number;
  terrainLodDistance: number;
  buildings: number;
  trees: number;
  clouds: number;
  roadTextureSize: number;
  maxPixelRatio: number;
  antialias: boolean;
  /** Real-map streaming (stage 63): grid cell size in metres, cull distance,
   * extraction caps sent to the read-only GTA reader. */
  realMapCellSize: number;
  realMapStreamDistance: number;
  realMapMaxInstances: number;
  realMapMaxModels: number;
}

export const QUALITY_CONFIGS: Record<QualityTier, QualityConfig> = {
  low: {
    terrainHighRes: 96,
    terrainLowRes: 64,
    terrainLodDistance: 2400,
    buildings: 1400,
    trees: 1000,
    clouds: 7,
    roadTextureSize: 1024,
    maxPixelRatio: 1,
    antialias: false,
    realMapCellSize: 700,
    realMapStreamDistance: 1800,
    realMapMaxInstances: 600,
    realMapMaxModels: 32,
  },
  medium: {
    terrainHighRes: 176,
    terrainLowRes: 96,
    terrainLodDistance: 2600,
    buildings: 3000,
    trees: 1900,
    clouds: 11,
    roadTextureSize: 1536,
    maxPixelRatio: 1.25,
    antialias: true,
    realMapCellSize: 500,
    realMapStreamDistance: 3200,
    realMapMaxInstances: 1200,
    realMapMaxModels: 64,
  },
  high: {
    terrainHighRes: 256,
    terrainLowRes: 128,
    terrainLodDistance: 2800,
    buildings: 4600,
    trees: 2600,
    clouds: 15,
    roadTextureSize: 2048,
    maxPixelRatio: 1.5,
    antialias: true,
    realMapCellSize: 400,
    realMapStreamDistance: 5000,
    realMapMaxInstances: 2400,
    realMapMaxModels: 96,
  },
};

export function detectQualityTier(input: {
  override?: QualityTier;
  search?: string;
  cores?: number;
  memoryGb?: number;
}): QualityTier {
  if (input.override) return input.override;
  const params = new URLSearchParams(input.search ?? '');
  const q = params.get('quality');
  if (q === 'low' || q === 'medium' || q === 'high') return q;
  const cores = input.cores ?? 4;
  const mem = input.memoryGb ?? 4;
  if (cores <= 2 || mem <= 2) return 'low';
  if (cores <= 4 || mem <= 4) return 'medium';
  return 'high';
}

export function pixelRatioFor(tier: QualityTier, devicePixelRatio: number): number {
  return Math.min(devicePixelRatio || 1, QUALITY_CONFIGS[tier].maxPixelRatio);
}
