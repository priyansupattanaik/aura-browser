<script lang="ts">
  import TopBar from '$lib/components/TopBar.svelte';
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let browserArea: HTMLElement;
  let resizeObserver: ResizeObserver;

  // We only need to sync SIZE now, not Position
  async function updateBrowserSize() {
    if (browserArea) {
      const rect = browserArea.getBoundingClientRect();
      if (rect.width > 0 && rect.height > 0) {
        // We send X/Y as 0 because it's handled by parent attachment
        invoke('resize_browser', { 
          width: rect.width, 
          height: rect.height, 
          x: 0, 
          y: 0 
        });
      }
    }
  }

  onMount(() => {
    // Launch Engine
    setTimeout(() => {
      invoke('navigate_browser', { url: 'https://www.google.com' });
      updateBrowserSize();
    }, 500);

    // Watch for resize
    resizeObserver = new ResizeObserver(() => updateBrowserSize());
    if (browserArea) resizeObserver.observe(browserArea);
    window.addEventListener('resize', updateBrowserSize);
  });

  onDestroy(() => {
    if (resizeObserver) resizeObserver.disconnect();
    window.removeEventListener('resize', updateBrowserSize);
  });
</script>

<div class="app-container">
  <TopBar />
  <div class="browser-placeholder" bind:this={browserArea}>
    </div>
</div>

<style>
  :global(body) { margin: 0; padding: 0; background: #1a1a1a; overflow: hidden; }
  .app-container { display: flex; flex-direction: column; height: 100vh; width: 100vw; }
  .browser-placeholder { flex-grow: 1; width: 100%; background: #222; }
</style>