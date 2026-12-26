<script lang="ts">
  let {
    title,
    text = '',
    compact = false,
    actionLabel = '',
    onaction = () => {},
  }: {
    title: string;
    text?: string;
    compact?: boolean;
    actionLabel?: string;
    onaction?: () => void;
  } = $props();
</script>

<div class={compact ? 'empty-state compact' : 'empty-state'} role="status">
  <div class="empty-visual" aria-hidden="true">
    <span class="orbit orbit-a"></span>
    <span class="orbit orbit-b"></span>
    <span class="core"></span>
  </div>
  <div class="empty-copy">
    <strong>{title}</strong>
    {#if text}<p>{text}</p>{/if}
    {#if actionLabel}
      <button class="empty-action" onclick={onaction}>{actionLabel}</button>
    {/if}
  </div>
</div>

<style>
  .empty-state {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px 13px;
    border-radius: 13px;
    border: 1px dashed rgba(84, 220, 208, 0.24);
    background: linear-gradient(135deg, rgba(47, 184, 173, 0.06), rgba(60, 140, 231, 0.04));
  }
  .empty-state.compact {
    gap: 10px;
    padding: 10px 11px;
    border-radius: 11px;
  }
  .empty-visual {
    position: relative;
    width: 42px;
    height: 42px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
  }
  .compact .empty-visual {
    width: 32px;
    height: 32px;
  }
  .orbit {
    position: absolute;
    inset: 0;
    border-radius: 50%;
    border: 1.5px dashed rgba(95, 227, 216, 0.5);
    will-change: transform;
  }
  .orbit-a {
    animation: orbitSpin 8s linear infinite;
  }
  .orbit-b {
    inset: 7px;
    border-style: solid;
    border-color: rgba(246, 196, 83, 0.45);
    border-inline-end-color: transparent;
    animation: orbitSpin 4.5s linear infinite reverse;
  }
  .compact .orbit-b {
    inset: 5px;
  }
  .core {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: radial-gradient(circle at 35% 35%, #a9f4ee, #2fb8ad);
    box-shadow: 0 0 12px rgba(95, 227, 216, 0.75);
    animation: corePulse 2.4s ease-in-out infinite;
  }
  .compact .core {
    width: 7px;
    height: 7px;
  }
  .empty-copy {
    min-width: 0;
    display: grid;
    gap: 3px;
  }
  .empty-copy strong {
    font-size: 11px;
    color: #e8f2fb;
  }
  .compact .empty-copy strong {
    font-size: 10.5px;
  }
  .empty-copy p {
    margin: 0;
    font-size: 10px;
    line-height: 1.8;
    color: #93a7bd;
  }
  .empty-action {
    justify-self: start;
    margin-top: 4px;
    font-family: inherit;
    font-size: 9.5px;
    border-radius: 8px;
    border: 1px solid rgba(84, 220, 208, 0.35);
    background: rgba(84, 220, 208, 0.12);
    color: #dcfffb;
    padding: 4px 8px;
    cursor: pointer;
  }
  @keyframes orbitSpin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }
  @keyframes corePulse {
    0%, 100% { transform: scale(1); opacity: 1; }
    50% { transform: scale(0.72); opacity: 0.6; }
  }
  @media (prefers-reduced-motion: reduce) {
    .orbit,
    .core {
      animation: none;
    }
  }
</style>
