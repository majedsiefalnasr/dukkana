import '@fontsource/cairo/arabic-400.css';
import '@fontsource/cairo/arabic-500.css';
import '@fontsource/cairo/arabic-600.css';
import '@fontsource/cairo/arabic-700.css';
import '@fontsource/cairo/latin-400.css';
import '@fontsource/cairo/latin-500.css';
import '@fontsource/cairo/latin-600.css';
import '@fontsource/cairo/latin-700.css';
import './index.css';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import i18n, { applyDocumentLocale } from './lib/i18n';
import { loadInitialLocale } from './lib/locale-persistence';

// Resolve the language before the first render so the shell never flips on launch.
const { locale } = await loadInitialLocale();
applyDocumentLocale(locale);
await i18n.changeLanguage(locale);

createRoot(document.getElementById('root')!).render(<App initialLocale={locale} />);
