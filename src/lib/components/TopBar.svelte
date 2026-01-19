<script lang="ts">
  import { tabStore } from '../stores/tabs';
  
  $: ({ tabs, activeTabId } = $tabStore);
  $: activeTab = tabs.find(t => t.id === activeTabId);
  
  let inputUrl = '';

  // CRITICAL FIX: Watch the URL specifically. 
  // Whenever activeTab.url changes (navigation, back, forward), update the input.
  $: if (activeTab) {
    // Only update if the input doesn't match the current tab (prevents overwriting while typing)
    // We check if it's NOT focused or if it's a programmatic change
    if (document.activeElement !== document.querySelector('.address-input')) {
        inputUrl = activeTab.url === 'about:blank' ? '' : activeTab.url;
    }
    // Force update if we just navigated (Back/Forward)
    if (activeTab.url !== inputUrl && activeTab.url !== 'about:blank') {
         inputUrl = activeTab.url;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter' && activeTab) {
      let query = inputUrl.trim();
      
      const isUrl = query.includes('.') && !query.includes(' ');
      
      if (isUrl) {
        if (!query.startsWith('http')) query = 'https://' + query;
      } else {
        // FIX: Use Google with 'igu=1' (Interface Global User).
        // This is a known developer flag that often allows Google to load in iframes.
        query = `https://www.google.com/search?igu=1&q=${encodeURIComponent(query)}`;
      }

      tabStore.navigate(activeTabId, query);
    }
  }

  function handleReload() {
    if (activeTabId) tabStore.reload(activeTabId);
  }
</script>

<div class="top-bar">
  <div class="drag-region" data-tauri-drag-region></div>

  <div class="tabs-container">
    {#each tabs as tab (tab.id)}
      <button 
        class="tab {tab.id === activeTabId ? 'active' : ''}"
        on:click={() => tabStore.setActive(tab.id)}
      >
        {#if tab.isLoading}
          <div class="spinner-small"></div>
        {/if}
        <span class="tab-title">{tab.title}</span>
        
        <span 
          class="close-btn" 
          role="button" 
          tabindex="0"
          on:click|stopPropagation={() => tabStore.closeTab(tab.id)} 
          on:keydown|stopPropagation={(e) => e.key === 'Enter' && tabStore.closeTab(tab.id)}
        >×</span>
      </button>
    {/each}
    <button class="add-btn" on:click={() => tabStore.addTab()}>+</button>
  </div>

  <div class="nav-bar">
    <button class="nav-btn" on:click={() => tabStore.goBack()} disabled={!activeTab || activeTab.currentIndex === 0}>←</button>
    <button class="nav-btn" on:click={() => tabStore.goForward()} disabled={!activeTab || activeTab.currentIndex >= activeTab.history.length - 1}>→</button>
    <button class="nav-btn" on:click={handleReload}>↻</button>
    
    <input 
      type="text" 
      class="address-input"
      bind:value={inputUrl}
      on:keydown={handleKeydown} 
      placeholder="Search or enter URL"
    />
  </div>
</div>

<style>
  .top-bar { background: #202020; display: flex; flex-direction: column; padding-top: 5px; }
  .drag-region { height: 10px; width: 100%; position: fixed; top: 0; left: 0; z-index: 9999; }
  .tabs-container { display: flex; align-items: flex-end; padding: 0 10px; background: #1a1a1a; height: 35px; }
  
  .tab { 
    padding: 6px 15px; margin-right: 5px; background: #2d2d2d; color: #888; border: none; 
    border-radius: 8px 8px 0 0; font-size: 12px; cursor: pointer; display: flex; 
    align-items: center; gap: 8px; transition: 0.2s; max-width: 150px; font-family: inherit;
  }
  .tab.active { background: #3b3b3b; color: #fff; }
  .close-btn:hover { color: #ff5f5f; }
  .add-btn { background: none; border: none; color: #888; font-size: 20px; cursor: pointer; padding: 0 10px; }
  
  .nav-bar { display: flex; padding: 8px 10px; gap: 10px; background: #3b3b3b; align-items: center; }
  .nav-btn { background: none; border: none; color: #ccc; cursor: pointer; font-size: 18px; }
  .nav-btn:disabled { color: #555; cursor: default; } 
  
  .address-input { 
    flex-grow: 1; background: #202020; border: none; border-radius: 20px; 
    padding: 8px 15px; color: #fff; font-size: 14px; outline: none; 
  }
  .address-input:focus { background: #151515; box-shadow: 0 0 0 2px #5a5a5a; }

  .spinner-small {
    width: 8px; height: 8px; border: 2px solid #888;
    border-top: 2px solid transparent; border-radius: 50%;
    animation: spin 1s linear infinite;
    margin-right: 5px;
  }
  @keyframes spin { 0% { transform: rotate(0deg); } 100% { transform: rotate(360deg); } }
</style>