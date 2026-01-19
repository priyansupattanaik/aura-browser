import { writable } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";

export interface Tab {
  id: string;
  title: string;
  url: string;
  isLoading: boolean;
}

function createTabStore() {
  const defaultUrl = "https://www.google.com"; // Google will work now!

  const initialTab: Tab = {
    id: "1",
    title: "Google",
    url: defaultUrl,
    isLoading: false,
  };

  const { subscribe, update } = writable<{ tabs: Tab[]; activeTabId: string }>({
    tabs: [initialTab],
    activeTabId: "1",
  });

  return {
    subscribe,

    // Add a new tab (UI Only)
    addTab: () =>
      update((state) => {
        const newId = Date.now().toString();
        const newTab: Tab = {
          id: newId,
          title: "New Tab",
          url: "https://www.google.com",
          isLoading: false,
        };
        // Tell Rust to load this URL
        invoke("navigate_browser", { url: newTab.url });
        return {
          tabs: [...state.tabs, newTab],
          activeTabId: newId,
        };
      }),

    setActive: (id: string) =>
      update((state) => {
        const tab = state.tabs.find((t) => t.id === id);
        if (tab) {
          // Switch the Rust View to this Tab's URL
          invoke("navigate_browser", { url: tab.url });
        }
        return { ...state, activeTabId: id };
      }),

    closeTab: (id: string) =>
      update((state) => {
        const newTabs = state.tabs.filter((t) => t.id !== id);
        if (newTabs.length === 0) {
          const resetTab = {
            id: Date.now().toString(),
            title: "Google",
            url: defaultUrl,
            isLoading: false,
          };
          invoke("navigate_browser", { url: defaultUrl });
          return { tabs: [resetTab], activeTabId: resetTab.id };
        }
        const newActive =
          state.activeTabId === id
            ? newTabs[newTabs.length - 1].id
            : state.activeTabId;
        return { tabs: newTabs, activeTabId: newActive };
      }),

    // NAVIGATE: The crucial function
    navigate: (id: string, url: string) =>
      update((state) => {
        // 1. Tell Rust to browse
        invoke("navigate_browser", { url: url });

        // 2. Update UI state
        return {
          ...state,
          tabs: state.tabs.map((t) =>
            t.id === id ? { ...t, url: url, title: "Loading..." } : t,
          ),
        };
      }),

    goBack: () => {
      invoke("go_back_browser");
    },

    goForward: () => {
      invoke("go_forward_browser");
    },
  };
}

export const tabStore = createTabStore();
