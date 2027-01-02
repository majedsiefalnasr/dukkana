import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vitest';
import { BackupPanelView, type BackupPanelViewProps } from './BackupPanel';
import { formatLocalTimestamp } from '../lib/backup';
import i18n from '../lib/i18n';
import { getDirection, type AppLocale } from '../lib/locale';

const baseStatus = {
  defaultTarget: '/shop/data/backups',
  defaultSameDisk: true,
  lastSuccessAt: '2027-01-01T22:30:00.000Z',
  lastSuccessKind: 'manual' as const,
  lastAttemptAt: '2027-01-01T22:35:00.000Z',
  lastAttemptOutcome: 'failure' as const,
  lastAttemptKind: 'manual' as const,
  automaticTarget: null,
  automaticEffectiveTarget: '/shop/data/backups',
  automaticSameDisk: true,
  automaticTargetAvailable: true,
  automaticSchedule: 'completed_today' as const,
  automaticRetentionCount: 7,
  automaticRetainedCopies: 4,
  lastAutomaticSuccessAt: '2027-01-01T22:15:00.000Z',
  lastAutomaticAttemptAt: '2027-01-01T22:15:00.000Z',
  lastAutomaticAttemptOutcome: 'success' as const,
};

function render(locale: AppLocale, overrides: Partial<BackupPanelViewProps> = {}) {
  const noop = vi.fn();
  return renderToStaticMarkup(
    <div dir={getDirection(locale)}>
      <BackupPanelView
        locale={locale}
        status={baseStatus}
        customPath=""
        targetInfo={null}
        stage={null}
        busy={false}
        error={null}
        lastCreated={null}
        timeZone="Asia/Riyadh"
        onCustomPathChange={noop}
        onUseDefault={noop}
        onInspect={noop}
        onCreate={noop}
        {...overrides}
      />
    </div>,
  );
}

describe('BackupPanelView', () => {
  it.each(['ar', 'en'] as const)(
    'renders RTL/LTR, same-disk warning, local-time last success with Latin digits, and failed attempt in %s',
    async (locale) => {
      await i18n.changeLanguage(locale);
      const html = render(locale);
      expect(html).toContain(`dir="${getDirection(locale)}"`);
      expect(html).toContain(i18n.t('backup.sameDiskWarning'));
      expect(html).toContain(i18n.t('backup.outcome.failure'));
      expect(html).toContain('2027');
      expect(html).toContain(formatLocalTimestamp(baseStatus.lastSuccessAt, locale, 'Asia/Riyadh'));
      expect(html).toContain(formatLocalTimestamp(baseStatus.lastAttemptAt, locale, 'Asia/Riyadh'));
      expect(html).not.toMatch(/[\u0660-\u0669]/);
      expect(html).toContain(i18n.t('backup.createManual'));
    },
  );

  it('hides same-disk warning when inspected target is on a separate disk', async () => {
    await i18n.changeLanguage('en');
    const html = render('en', {
      customPath: '/Volumes/USB',
      targetInfo: { path: '/Volumes/USB', exists: true, writable: true, sameDisk: false },
    });
    expect(html).not.toContain('backup-same-disk-warning');
    expect(html).toContain('/Volumes/USB');
  });

  it('shows progress with aria-busy and disables actions during backup', async () => {
    await i18n.changeLanguage('ar');
    const html = render('ar', {
      busy: true,
      stage: 'verifying',
      error: 'backup_target_unavailable',
    });
    expect(html).toContain('aria-busy="true"');
    expect(html).toContain(i18n.t('backup.stages.verifying'));
    expect(html).toMatch(/<button[^>]* disabled=""/);
    expect(html).not.toContain('backup-error');
  });

  it.each(['ar', 'en'] as const)('renders target errors cleanly in %s', async (locale) => {
    await i18n.changeLanguage(locale);
    const html = render(locale, { error: 'backup_target_full' });
    expect(html).toContain('role="alert"');
    expect(html).toContain(i18n.t('backup.errors.backup_target_full'));
  });

  it.each(['ar', 'en'] as const)(
    'renders automatic schedule, retention, localized last automatic success, and unavailable target warning in %s',
    async (locale) => {
      await i18n.changeLanguage(locale);
      const html = render(locale, {
        status: {
          ...baseStatus,
          automaticTarget: '/Volumes/Missing',
          automaticEffectiveTarget: '/Volumes/Missing',
          automaticSameDisk: false,
          automaticTargetAvailable: false,
          automaticSchedule: 'due',
          automaticRetainedCopies: 7,
          lastAutomaticAttemptOutcome: 'failure',
        },
      });
      expect(html).toContain(i18n.t('backup.automatic.due'));
      expect(html).toContain('7 / 7');
      expect(html).toContain(formatLocalTimestamp(baseStatus.lastAutomaticSuccessAt, locale, 'Asia/Riyadh'));
      expect(html).not.toMatch(/[\u0660-\u0669]/);
      expect(html).toContain(i18n.t('backup.automatic.targetUnavailable'));
      expect(html).toContain(i18n.t('backup.automatic.lastAttemptFailed'));
    },
  );

  it('shows completed_today state and automatic target save/reset controls appropriately', async () => {
    await i18n.changeLanguage('en');
    const htmlWithControls = render('en', {
      customPath: '/Volumes/USB/backups',
      status: {
        ...baseStatus,
        automaticTarget: '/Volumes/USB/old-backups',
        automaticEffectiveTarget: '/Volumes/USB/old-backups',
        automaticSchedule: 'completed_today',
      },
      onSaveAutomaticTarget: vi.fn(),
      onResetAutomaticTarget: vi.fn(),
    });
    expect(htmlWithControls).toContain(i18n.t('backup.automatic.completedToday'));
    expect(htmlWithControls).toContain('data-testid="backup-automatic-save-target"');
    expect(htmlWithControls).toContain('data-testid="backup-automatic-reset-target"');

    const htmlWithoutControls = render('en', {
      customPath: '',
      status: { ...baseStatus, automaticTarget: null },
      onSaveAutomaticTarget: vi.fn(),
      onResetAutomaticTarget: vi.fn(),
    });
    expect(htmlWithoutControls).not.toContain('data-testid="backup-automatic-save-target"');
    expect(htmlWithoutControls).not.toContain('data-testid="backup-automatic-reset-target"');
  });
});
