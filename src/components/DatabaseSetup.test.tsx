import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vitest';
import { DatabaseSetupView } from './DatabaseSetup';
import { RestorePanel } from './RestorePanel';
import i18n from '../lib/i18n';
import { getDirection, type AppLocale } from '../lib/locale';
import { restoreMode, type DatabaseStatus, type RecoveryKeyRedisplay } from '../lib/database-status';

const syntheticKey = 'AGE-SECRET-KEY-PQ-1' + 'Q'.repeat(58);
function render(
  locale: AppLocale,
  status: DatabaseStatus,
  recoveryKey: string | null = null,
  saved = false,
  busy = false,
  redisplay: RecoveryKeyRedisplay | null = null,
) {
  const noop = vi.fn();
  return renderToStaticMarkup(
    <div dir={getDirection(locale)}>
      <DatabaseSetupView
        status={status}
        recoveryKey={recoveryKey}
        saved={saved}
        busy={busy}
        redisplay={redisplay}
        onSaved={noop}
        onHide={noop}
        onReveal={noop}
        onInitialize={noop}
        onConfirm={noop}
        onRetry={noop}
        onRequestRedisplay={noop}
      />
    </div>,
  );
}

describe('database setup view', () => {
  it.each(['ar', 'en'] as const)('renders setup and loss/trust boundaries in %s', async (locale) => {
    await i18n.changeLanguage(locale);
    const fresh = render(locale, { state: 'setup_required' });
    expect(fresh).toContain(`dir="${getDirection(locale)}"`);
    expect(fresh).toContain(i18n.t('database.initialize'));
    const noop = vi.fn();
    const first = renderToStaticMarkup(
      <RestorePanel existing={false} open onOpen={noop} onCancel={noop} onRestored={noop} />,
    );
    expect(first).toContain(i18n.t('database.restore.archive'));
    expect(first).toContain('type="password"');
    expect(first).not.toContain(i18n.t('database.restore.warning'));
    const existing = renderToStaticMarkup(
      <RestorePanel existing open onOpen={noop} onCancel={noop} onRestored={noop} />,
    );
    expect(existing).toContain(i18n.t('database.restore.warning'));
    expect(existing).toContain(i18n.t('database.restore.confirm'));
    expect(existing).toMatch(/<button[^>]* disabled=""/);
    const pending = render(locale, { state: 'confirmation_required' });
    expect(pending).toContain(i18n.t('database.lossRisk'));
    expect(pending).toContain(i18n.t('database.trust'));
    expect(i18n.exists('database.auditTrust')).toBe(true);
    expect(pending).toContain(i18n.t('database.auditTrust'));
    expect(pending).toContain(i18n.t('database.showKey'));
    expect(pending).not.toContain(syntheticKey);
    const revealed = render(locale, { state: 'confirmation_required' }, syntheticKey);
    expect(revealed).toContain(syntheticKey);
    expect(revealed).toContain('dir="ltr"');
    expect(revealed).toMatch(/<button[^>]* disabled=""/);
    const confirmed = render(locale, { state: 'confirmation_required' }, syntheticKey, true);
    expect(confirmed).not.toMatch(/<button[^>]* disabled=""/);
  });
  it.each(['ar', 'en'] as const)('explains deferred key re-display without a secret in %s', async (locale) => {
    await i18n.changeLanguage(locale);
    const status: DatabaseStatus = { state: 'ready', databaseId: 'd'.repeat(64), schemaVersion: 1 };
    const ready = render(locale, status, syntheticKey);
    expect(ready).toContain(`dir="${getDirection(locale)}"`);
    expect(ready).toContain(i18n.t('database.trust'));
    expect(ready).toContain(i18n.t('database.auditTrust'));
    expect(ready).toContain(i18n.t('database.oldBackups'));
    expect(ready).toContain(i18n.t('database.lostKey'));
    expect(ready).not.toContain('role="alert"');
    const deferred = render(locale, status, syntheticKey, false, false, 'verification_unavailable');
    expect(deferred).toContain(i18n.t('database.redisplay.verification_unavailable'));
    expect(deferred).not.toContain('<button');
    const failed = render(locale, status, syntheticKey, false, false, 'failed');
    expect(failed).toContain(i18n.t('database.redisplay.failed'));
    expect(failed).toContain('recovery-key-redisplay"');
    for (const html of [ready, deferred, failed]) expect(html).not.toContain(syntheticKey);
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
  it.each(['ar', 'en'] as const)('offers a warned, confirmation-gated exceptional Restore in %s', async (locale) => {
    await i18n.changeLanguage(locale);
    const status: DatabaseStatus = { state: 'recovery_required', reason: 'database_invalid' };
    expect(restoreMode(status)).toBe('exceptional');
    const view = render(locale, status);
    expect(view).toContain(i18n.t('database.recoveryGuidance'));
    expect(view).toContain(i18n.t('database.diagnosticCode'));
    expect(view).toContain(i18n.t('database.retry'));
    const noop = vi.fn();
    const panel = renderToStaticMarkup(
      <RestorePanel existing={false} exceptional open onOpen={noop} onCancel={noop} onRestored={noop} />,
    );
    expect(panel).toContain(i18n.t('database.restore.exceptionalWarning'));
    expect(panel).toContain(i18n.t('database.restore.exceptionalConfirm'));
    expect(panel).toContain(i18n.t('database.restore.preservationTarget'));
    expect(panel).not.toContain(i18n.t('database.restore.warning'));
    expect(panel).toMatch(
      /<button[^>]* disabled=""[^>]*data-testid="restore-submit"|data-testid="restore-submit"[^>]* disabled=""/,
    );
    for (const reason of [
      'restore_preservation_failed',
      'restore_preservation_full',
      'restore_preservation_unavailable',
    ])
      expect(i18n.exists(`database.errors.${reason}`)).toBe(true);
  });
  it('offers Restore only where the native side accepts it', () => {
    expect(restoreMode({ state: 'setup_required' })).toBe('first');
    expect(restoreMode({ state: 'ready', databaseId: 'd'.repeat(64), schemaVersion: 1 })).toBe('existing');
    for (const reason of ['storage_unavailable', 'already_owned', 'operation_failed'] as const)
      expect(restoreMode({ state: 'recovery_required', reason })).toBeNull();
    expect(restoreMode({ state: 'loading' })).toBeNull();
    expect(restoreMode({ state: 'confirmation_required' })).toBeNull();
  });
});
