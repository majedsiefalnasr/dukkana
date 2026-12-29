import { useEffect } from 'react';
import { createRoot } from 'react-dom/client';
import { invoke, isTauri } from '@tauri-apps/api/core';

function App() {
  useEffect(() => {
    if (isTauri()) {
      void invoke('shell_ready').catch(console.error);
    }
  }, []);

  return (
    <main>
      <h1>Dukkana</h1>
    </main>
  );
}

createRoot(document.getElementById('root')!).render(<App />);
