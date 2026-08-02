import { writable } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";

export interface Tab {
  id: string;
  title: string;
  url: string;
  isLoading: boolean;
  history: string[]; // Restored
  currentIndex: number; // Restored
}

function createTabStore() {
  const defaultUrl = "https://www.google.com";

  const initialTab: Tab = {
    id: "1",
    title: "Google",
    url: defaultUrl,
    isLoading: false,
    history: [defaultUrl],
    currentIndex: 0,
  };

  const { subscribe, update } = writable<{ tabs: Tab[]; activeTabId: string }>({
    tabs: [initialTab],
    activeTabId: "1",
  });

  return {
    subscribe,

    addTab: () =>
      update((state) => {
        const newId = Date.now().toString();
        const newTab: Tab = {
          id: newId,
          title: "New Tab",
          url: "https://www.google.com",
          isLoading: false,
          history: ["https://www.google.com"],
          currentIndex: 0,
        };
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
            history: [defaultUrl],
            currentIndex: 0,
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

    navigate: (id: string, url: string) =>
      update((state) => {
        invoke("navigate_browser", { url: url });

        return {
          ...state,
          tabs: state.tabs.map((t) => {
            if (t.id !== id) return t;

            // Logic: Slice history if we were in the middle, then add new URL
            const newHistory = t.history.slice(0, t.currentIndex + 1);
            newHistory.push(url);

            return {
              ...t,
              url: url,
              title: "Loading...",
              history: newHistory,
              currentIndex: newHistory.length - 1,
            };
          }),
        };
      }),

    goBack: () =>
      update((state) => {
        invoke("go_back_browser");
        return {
          ...state,
          tabs: state.tabs.map((t) => {
            if (t.id === state.activeTabId && t.currentIndex > 0) {
              const newIndex = t.currentIndex - 1;
              return {
                ...t,
                currentIndex: newIndex,
                url: t.history[newIndex],
              };
            }
            return t;
          }),
        };
      }),

    goForward: () =>
      update((state) => {
        invoke("go_forward_browser");
        return {
          ...state,
          tabs: state.tabs.map((t) => {
            if (
              t.id === state.activeTabId &&
              t.currentIndex < t.history.length - 1
            ) {
              const newIndex = t.currentIndex + 1;
              return {
                ...t,
                currentIndex: newIndex,
                url: t.history[newIndex],
              };
            }
            return t;
          }),
        };
      }),
  };
}

export const tabStore = createTabStore();
