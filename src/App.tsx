import { useEffect, useState } from 'react';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { MotionConfig, motion, useReducedMotion } from 'motion/react';
import { useTranslation } from 'react-i18next';
import { version } from '../src-tauri/tauri.conf.json';
import { DatabaseSetup } from './components/DatabaseSetup';
import { Button } from './components/ui/button';
import { formatNumber } from './lib/format';
import { applyDocumentLocale } from './lib/i18n';
import { getDirection, type AppLocale } from './lib/locale';
import { persistLocalePreference } from './lib/locale-persistence';
import { runMeasurementIfRequested, waitForShellFonts } from './lib/measure';
import { getShellTransitionConfig } from './lib/motion';
import { loadServerStatus, type ServerStatus } from './lib/server-status';

type ShellView = 'home' | 'status';

export function App({ initialLocale }: { initialLocale: AppLocale }) {
  const { t, i18n } = useTranslation();
  const prefersReducedMotion = useReducedMotion() ?? false;
  const [locale, setLocale] = useState<AppLocale>(initialLocale);
  const [activeView, setActiveView] = useState<ShellView>('home');
  const [serverStatus, setServerStatus] = useState<ServerStatus>({ state: 'loading' });
  const dir = getDirection(locale);
  const transitionConfig = getShellTransitionConfig(prefersReducedMotion, dir);

  useEffect(() => {
    let active = true;

    async function signalReady() {
      if (typeof document !== 'undefined' && 'fonts' in document) {
        try {
          await waitForShellFonts();
        } catch {
          // Continue readiness signal even if fonts API fails.
        }
      }

      if (active && isTauri()) {
        try {
          await invoke('shell_ready');
          await runMeasurementIfRequested();
        } catch (error) {
          console.error(error);
        }
      }
    }

    void signalReady();
    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    let active = true;

    void loadServerStatus().then((status) => {
      if (active) setServerStatus(status);
    });

    return () => {
      active = false;
    };
  }, []);

  function handleLocaleChange(nextLocale: AppLocale) {
    if (nextLocale === locale) return;
    setLocale(nextLocale);
    applyDocumentLocale(nextLocale);
    void i18n.changeLanguage(nextLocale);
    void persistLocalePreference(nextLocale);
  }

  return (
    <MotionConfig reducedMotion="user">
      <div
        id="app-shell"
        data-testid="app-shell"
        data-locale={locale}
        data-dir={dir}
        data-reduced-motion={String(prefersReducedMotion)}
        dir={dir}
        className="flex min-h-screen bg-background text-foreground"
      >
        <aside
          id="shell-sidebar"
          data-testid="shell-sidebar"
          className="flex w-60 shrink-0 flex-col border-e border-border bg-card p-4"
        >
          <div className="mb-6 flex items-center justify-between gap-2">
            <span data-testid="shell-brand" className="text-lg font-bold tracking-tight text-foreground">
              {t('appName')}
            </span>
          </div>

          <nav
            id="shell-nav"
            data-testid="shell-nav"
            aria-label={t('nav.label')}
            className="flex flex-1 flex-col gap-1"
          >
            <Button
              id="nav-home"
              data-testid="nav-home"
              variant={activeView === 'home' ? 'default' : 'ghost'}
              aria-current={activeView === 'home' ? 'page' : undefined}
              className="justify-start text-start"
              onClick={() => setActiveView('home')}
            >
              {t('nav.home')}
            </Button>
            <Button
              id="nav-status"
              data-testid="nav-status"
              variant={activeView === 'status' ? 'default' : 'ghost'}
              aria-current={activeView === 'status' ? 'page' : undefined}
              className="justify-start text-start"
              onClick={() => setActiveView('status')}
            >
              {t('nav.status')}
            </Button>
          </nav>

          <div data-testid="shell-version" className="border-t border-border pt-3 text-xs text-muted-foreground">
            <span>{t('meta.versionLabel')}: </span>
            <span dir="ltr">{version}</span>
          </div>
        </aside>

        <div className="flex min-w-0 flex-1 flex-col">
          <header
            id="shell-header"
            data-testid="shell-header"
            className="flex items-center justify-between gap-4 border-b border-border bg-card px-6 py-4"
          >
            <h1 id="shell-title" data-testid="shell-title" className="text-xl font-semibold text-start">
              {activeView === 'home' ? t('home.title') : t('status.title')}
            </h1>

            <div
              id="language-switcher"
              data-testid="language-switcher"
              role="group"
              aria-label={t('language.label')}
              className="flex items-center gap-1 rounded-lg border border-border bg-muted p-1"
            >
              <Button
                id="lang-ar"
                data-testid="lang-ar"
                variant={locale === 'ar' ? 'default' : 'ghost'}
                aria-pressed={locale === 'ar'}
                onClick={() => handleLocaleChange('ar')}
              >
                {t('language.ar')}
              </Button>
              <Button
                id="lang-en"
                data-testid="lang-en"
                variant={locale === 'en' ? 'default' : 'ghost'}
                aria-pressed={locale === 'en'}
                onClick={() => handleLocaleChange('en')}
              >
                {t('language.en')}
              </Button>
            </div>
          </header>

          <main id="shell-content" data-testid="shell-content" className="flex-1 overflow-auto p-6">
            <motion.div
              key={`${locale}-${activeView}`}
              data-testid="shell-transition"
              data-motion-reduced={String(prefersReducedMotion)}
              initial={transitionConfig.initial}
              animate={transitionConfig.animate}
              transition={transitionConfig.transition}
              className="rounded-lg border border-border bg-card p-6 text-start"
            >
              <h2 className="mb-2 text-lg font-semibold">
                {activeView === 'home' ? t('home.title') : t('status.title')}
              </h2>
              <p className="mb-6 text-sm text-muted-foreground">
                {activeView === 'home' ? t('home.description') : t('status.description')}
              </p>

              <dl className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                <div className="rounded-md border border-border bg-muted/50 p-3">
                  <dt className="text-xs font-medium text-muted-foreground">{t('meta.directionLabel')}</dt>
                  <dd data-testid="shell-direction" className="mt-1 text-sm font-semibold">
                    {t('meta.directionValue')}
                  </dd>
                </div>

                <div className="rounded-md border border-border bg-muted/50 p-3">
                  <dt className="text-xs font-medium text-muted-foreground">{t('meta.fontLabel')}</dt>
                  <dd data-testid="shell-font" className="mt-1 text-sm font-semibold">
                    {t('meta.fontValue')}
                  </dd>
                </div>

                <div className="rounded-md border border-border bg-muted/50 p-3">
                  <dt className="text-xs font-medium text-muted-foreground">{t('meta.digitsLabel')}</dt>
                  <dd data-testid="shell-number-sample" className="mt-1 text-sm font-semibold">
                    {formatNumber(1234567890, locale)}
                  </dd>
                </div>

                <div className="rounded-md border border-border bg-muted/50 p-3 sm:col-span-3">
                  <dt className="text-xs font-medium text-muted-foreground">{t('meta.motionLabel')}</dt>
                  <dd data-testid="shell-motion-status" className="mt-1 text-sm font-semibold">
                    {prefersReducedMotion ? t('meta.motionReduced') : t('meta.motionActive')}
                  </dd>
                </div>
                <div className="rounded-md border border-border bg-muted/50 p-3 sm:col-span-3">
                  <dt className="text-xs font-medium text-muted-foreground">{t('server.label')}</dt>
                  <dd role="status" data-testid="server-status" className="mt-1 text-sm font-semibold">
                    {t(`server.${serverStatus.state}`)}
                    {serverStatus.state === 'running' && (
                      <span className="block font-normal" dir="ltr">
                        127.0.0.1:{serverStatus.port}
                      </span>
                    )}
                  </dd>
                </div>
              </dl>
            </motion.div>
            <DatabaseSetup key={activeView} />
          </main>
        </div>
      </div>
    </MotionConfig>
  );
}

export default App;
