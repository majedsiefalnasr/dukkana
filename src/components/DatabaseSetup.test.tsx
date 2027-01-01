import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vitest';
import { DatabaseSetupView } from './DatabaseSetup';
import i18n from '../lib/i18n';
import { getDirection, type AppLocale } from '../lib/locale';
import type { DatabaseStatus } from '../lib/database-status';

const syntheticKey = 'AGE-SECRET-KEY-PQ-1' + 'Q'.repeat(58);
function render(
  locale: AppLocale,
  status: DatabaseStatus,
  recoveryKey: string | null = null,
  saved = false,
  busy = false,
) {
  const noop = vi.fn();
  return renderToStaticMarkup(
    <div dir={getDirection(locale)}>
      <DatabaseSetupView
        status={status}
        recoveryKey={recoveryKey}
        saved={saved}
        busy={busy}
        onSaved={noop}
        onHide={noop}
        onReveal={noop}
        onInitialize={noop}
        onConfirm={noop}
        onRetry={noop}
      />
    </div>,
  );
}

describe('database setup view', () => {
  it.each(['ar', 'en'] as const)('renders setup and loss/trust boundaries in %s', async (locale) => {
    await i18n.changeLanguage(locale);
    const fresh = render(locale, { state: 'setup_required' });
    expect(fresh).toContain(`dir="${getDirection(locale)}"`);
    expect(fresh).toContain(i18n.t('database.restorePending'));
    const pending = render(locale, { state: 'confirmation_required' });
    expect(pending).toContain(i18n.t('database.lossRisk'));
    expect(pending).toContain(i18n.t('database.trust'));
    expect(pending).toContain(i18n.t('database.showKey'));
    expect(pending).not.toContain(syntheticKey);
    const revealed = render(locale, { state: 'confirmation_required' }, syntheticKey);
    expect(revealed).toContain(syntheticKey);
    expect(revealed).toContain('dir="ltr"');
    expect(revealed).toMatch(/<button[^>]* disabled=""/);
    const confirmed = render(locale, { state: 'confirmation_required' }, syntheticKey, true);
    expect(confirmed).not.toMatch(/<button[^>]* disabled=""/);
  });
  it('shows progress without a reveal action or stale alert', async () => {
    await i18n.changeLanguage('en');
    const confirming = render('en', { state: 'confirmation_required' }, syntheticKey, true, true);
    expect(confirming).toContain('aria-busy="true"');
    expect(confirming).toContain(i18n.t('database.pending'));
    expect(confirming).not.toContain(syntheticKey);
    expect(confirming).not.toContain('database-reveal');
    const retry = render('en', { state: 'recovery_required', reason: 'key_denied' }, null, false, true);
    expect(retry).not.toContain('role="alert"');
  });
  it.each(['ar', 'en'] as const)('never renders a stale secret in ready and recovery states in %s', async (locale) => {
    await i18n.changeLanguage(locale);
    const ready = render(locale, { state: 'ready', databaseId: 'd'.repeat(64), schemaVersion: 1 }, syntheticKey);
    expect(ready).toContain(i18n.t('database.ready'));
    expect(ready).not.toContain(syntheticKey);
    const error = render(locale, { state: 'recovery_required', reason: 'key_denied' }, syntheticKey);
    expect(error).toContain(i18n.t('database.errors.key_denied'));
    expect(error).not.toContain(syntheticKey);
  });
  it.each(['ar', 'en'] as const)(
    'renders upgrade failure and unsupported schema guidance without partial readiness in %s',
    async (locale) => {
      await i18n.changeLanguage(locale);
      for (const reason of [
        'migration_failed',
        'schema_unsupported',
        'backup_target_unavailable',
        'backup_target_full',
        'backup_too_large',
        'backup_verification_failed',
      ] as const) {
        const html = render(locale, { state: 'recovery_required', reason }, syntheticKey);
        expect(html).toContain(`dir="${getDirection(locale)}"`);
        expect(html).toContain(i18n.t(`database.errors.${reason}`));
        expect(html).toContain(i18n.t('database.recoveryGuidance'));
        expect(html).not.toContain('data-state="ready"');
        expect(html).not.toContain(syntheticKey);
      }
    },
  );
});
