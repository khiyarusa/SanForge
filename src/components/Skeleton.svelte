<script lang="ts">
  let { rows = 3, label = 'در حال بارگذاری…' }: { rows?: number; label?: string } = $props();
  const lineWidths = ['78%', '64%', '84%', '58%', '72%'];
</script>

<div class="skeleton-block" role="status" aria-live="polite" aria-busy="true">
  <span class="sr-only">{label}</span>
  <div class="skeleton-head" aria-hidden="true">
    <span class="skeleton sk-line" style="width:42%"></span>
    <span class="skeleton sk-pill"></span>
  </div>
  {#each Array.from({ length: Math.max(1, rows) }, (_, i) => i) as i (i)}
    <span class="skeleton sk-row" style={`width:${lineWidths[i % lineWidths.length]}`} aria-hidden="true"></span>
  {/each}
</div>

<style>
  .skeleton-block {
    display: grid;
    gap: 7px;
    padding: 11px;
    border-radius: 12px;
    border: 1px solid rgba(255, 255, 255, 0.07);
    background: rgba(255, 255, 255, 0.025);
  }
  .skeleton-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
</style>
