<script lang="ts">
  import TopBar from '$lib/components/TopBar.svelte';
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let browserArea: HTMLElement;
  let resizeObserver: ResizeObserver;
  let statusMessage = "Waiting for Engine...";

  async function updateBrowserPosition() {
    if (browserArea) {
      const rect = browserArea.getBoundingClientRect();
      if (rect.width > 0 && rect.height > 0) {
        try {
          await invoke('resize_browser', { 
            width: rect.width, 
            height: rect.height, 
            x: rect.x, 
            y: rect.y 
          });
        } catch (e) {
            // Ignore resize errors during startup
        }
      }
    }
  }

  onMount(async () => {
    console.log("SVELTE: Component Mounted");
    
    // Give the Rust window 1 second to fully settle before we ask it to spawn the browser
    setTimeout(async () => {
        try {
            console.log("SVELTE: Invoking navigation...");
            await invoke('navigate_browser', { url: 'https://www.google.com' });
            statusMessage = "Engine Active";
            updateBrowserPosition();
        } catch (e) {
            console.error("SVELTE ERROR:", e);
            statusMessage = "Connection Failed: " + JSON.stringify(e);
        }
    }, 1000);

    resizeObserver = new ResizeObserver(() => updateBrowserPosition());
    if (browserArea) resizeObserver.observe(browserArea);
    window.addEventListener('resize', updateBrowserPosition);
    window.addEventListener('move', updateBrowserPosition);
  });

  onDestroy(() => {
    if (resizeObserver) resizeObserver.disconnect();
    window.removeEventListener('resize', updateBrowserPosition);
  });
</script>

<div class="app-container">
  <TopBar />
  <div class="browser-placeholder" bind:this={browserArea}>
    <div class="instruction">
      <h2 style="color: yellow; background: black; padding: 10px;">STATUS: {statusMessage}</h2>
    </div>
  </div>
</div>

<style>
  :global(body) {
    margin: 0; padding: 0; background-color: #333; /* Dark Grey base */
    color: #ffffff; font-family: sans-serif; overflow: hidden;
  }
  .app-container { display: flex; flex-direction: column; height: 100vh; width: 100vw; }
  .browser-placeholder {
    flex-grow: 1; width: 100%;
    background: #444; /* Slightly lighter grey */
    display: flex; align-items: center; justify-content: center;
  }
</style>