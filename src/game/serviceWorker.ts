export function registerServiceWorker(url: string, nav: Navigator = navigator) {
  if (!('serviceWorker' in nav)) return;
  window.addEventListener(
    'load',
    () => {
      nav.serviceWorker.register(url).catch(runWithoutOfflineCache);
    },
    { once: true },
  );
}

function runWithoutOfflineCache() {}
