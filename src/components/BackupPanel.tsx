import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from './ui/button';
import {
  createManualBackup,
  formatLocalTimestamp,
  inspectBackupTarget,
  loadBackupStatus,
  runAutomaticBackupIfDue,
  setAutomaticBackupTarget,
  subscribeBackupProgress,
  type BackupError,
  type BackupRecord,
  type BackupStage,
  type BackupStatus,
  type BackupTargetInfo,
} from '../lib/backup';
import type { AppLocale } from '../lib/locale';
import { formatNumber } from '../lib/format';

export function BackupPanel() {
  const { i18n } = useTranslation();
  const locale: AppLocale = i18n.language === 'en' ? 'en' : 'ar';
  const [status, setStatus] = useState<BackupStatus | null>(null);
  const [customPath, setCustomPath] = useState('');
  const [targetInfo, setTargetInfo] = useState<BackupTargetInfo | null>(null);
  const [stage, setStage] = useState<BackupStage | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<BackupError | null>(null);
  const [lastCreated, setLastCreated] = useState<BackupRecord | null>(null);
  const [autoNotice, setAutoNotice] = useState<'targetSaved' | 'completedToday' | null>(null);
  const request = useRef(0);

  useEffect(() => {
    const ticket = ++request.current;
    void loadBackupStatus().then((result) => {
      if (ticket !== request.current) return;
      if (result.ok) {
        setStatus(result.value);
      } else {
        setError(result.error);
      }
    });
    let unlisten: (() => void) | undefined;
    let active = true;
    void subscribeBackupProgress((nextStage, kind) => {
      if (!active) return;
      setStage(nextStage);
      if (kind === 'automatic' && (nextStage === 'complete' || nextStage === 'failed')) {
        const refreshTicket = request.current;
        void loadBackupStatus().then((result) => {
          if (active && refreshTicket === request.current && result.ok) {
            setStatus(result.value);
          }
        });
      }
    }).then((fn) => {
      if (active) unlisten = fn;
      else fn();
    });
    return () => {
      active = false;
      request.current++;
      unlisten?.();
    };
  }, []);

  async function refreshStatus(ticket: number) {
    const result = await loadBackupStatus();
    if (ticket !== request.current) return;
    if (result.ok) setStatus(result.value);
  }

  async function handleInspect() {
    const ticket = ++request.current;
    setError(null);
    setAutoNotice(null);
    setBusy(true);
    const trimmed = customPath.trim();
    const result = await inspectBackupTarget(trimmed.length > 0 ? trimmed : null);
    if (ticket !== request.current) return;
    if (result.ok) {
      setTargetInfo(result.value);
    } else {
      setTargetInfo(null);
      setError(result.error);
    }
    setBusy(false);
  }

  async function handleCreate() {
    const ticket = ++request.current;
    setError(null);
    setAutoNotice(null);
    setLastCreated(null);
    setStage('snapshotting');
    setBusy(true);
    const trimmed = customPath.trim();
    const result = await createManualBackup(trimmed.length > 0 ? trimmed : null);
    if (ticket !== request.current) return;
    if (result.ok) {
      setLastCreated(result.value);
      setStage('complete');
    } else {
      setStage('failed');
      setError(result.error);
    }
    await refreshStatus(ticket);
    if (ticket !== request.current) return;
    setBusy(false);
  }

  async function handleSaveAutomaticTarget() {
    const ticket = ++request.current;
    setError(null);
    setAutoNotice(null);
    setBusy(true);
    const trimmed = customPath.trim();
    const result = await setAutomaticBackupTarget(trimmed.length > 0 ? trimmed : null);
    if (ticket !== request.current) return;
    if (result.ok) {
      setTargetInfo(result.value);
      setAutoNotice('targetSaved');
    } else {
      setError(result.error);
    }
    await refreshStatus(ticket);
    if (ticket !== request.current) return;
    setBusy(false);
  }

  async function handleResetAutomaticTarget() {
    const ticket = ++request.current;
    setError(null);
    setAutoNotice(null);
    setBusy(true);
    const result = await setAutomaticBackupTarget(null);
    if (ticket !== request.current) return;
    if (result.ok) {
      setTargetInfo(null);
      setCustomPath('');
      setAutoNotice('targetSaved');
    } else {
      setError(result.error);
    }
    await refreshStatus(ticket);
    if (ticket !== request.current) return;
    setBusy(false);
  }

  async function handleRunAutomatic() {
    const ticket = ++request.current;
    setError(null);
    setAutoNotice(null);
    setLastCreated(null);
    setBusy(true);
    const result = await runAutomaticBackupIfDue();
    if (ticket !== request.current) return;
    if (result.ok) {
      if (result.value) {
        setLastCreated(result.value);
        setStage('complete');
      } else {
        setAutoNotice('completedToday');
      }
    } else {
      setStage('failed');
      setError(result.error);
    }
    await refreshStatus(ticket);
    if (ticket !== request.current) return;
    setBusy(false);
  }

  return (
    <BackupPanelView
      locale={locale}
      status={status}
      customPath={customPath}
      targetInfo={targetInfo}
      stage={stage}
      busy={busy}
      error={error}
      lastCreated={lastCreated}
      autoNotice={autoNotice}
      onCustomPathChange={(value) => {
        setCustomPath(value);
        setTargetInfo(null);
        setAutoNotice(null);
      }}
      onUseDefault={() => {
        setCustomPath('');
        setTargetInfo(null);
        setError(null);
        setAutoNotice(null);
      }}
      onInspect={() => void handleInspect()}
      onCreate={() => void handleCreate()}
      onSaveAutomaticTarget={() => void handleSaveAutomaticTarget()}
      onResetAutomaticTarget={() => void handleResetAutomaticTarget()}
      onRunAutomatic={() => void handleRunAutomatic()}
    />
  );
}

export interface BackupPanelViewProps {
  locale: AppLocale;
  status: BackupStatus | null;
  customPath: string;
  targetInfo: BackupTargetInfo | null;
  stage: BackupStage | null;
  busy: boolean;
  error: BackupError | null;
  lastCreated: BackupRecord | null;
  autoNotice?: 'targetSaved' | 'completedToday' | null;
  timeZone?: string;
  onCustomPathChange: (value: string) => void;
  onUseDefault: () => void;
  onInspect: () => void;
  onCreate: () => void;
  onSaveAutomaticTarget?: () => void;
  onResetAutomaticTarget?: () => void;
  onRunAutomatic?: () => void;
}

export function BackupPanelView({
  locale,
  status,
  customPath,
  targetInfo,
  stage,
  busy,
  error,
  lastCreated,
  autoNotice = null,
  timeZone,
  onCustomPathChange,
  onUseDefault,
  onInspect,
  onCreate,
  onSaveAutomaticTarget,
  onResetAutomaticTarget,
  onRunAutomatic,
}: BackupPanelViewProps) {
  const { t } = useTranslation();
  const sameDisk = targetInfo ? targetInfo.sameDisk : (status?.automaticSameDisk ?? status?.defaultSameDisk ?? false);
  const activeTarget = targetInfo ? targetInfo.path : customPath.trim() || status?.defaultTarget || '';

  return (
    <section
      className="mt-6 space-y-4 rounded-md border border-border p-4"
      aria-labelledby="backup-heading"
      data-testid="backup-panel"
      aria-busy={busy}
    >
      <div className="space-y-1">
        <h3 id="backup-heading" className="font-semibold">
          {t('backup.title')}
        </h3>
        <p className="text-sm text-muted-foreground">{t('backup.description')}</p>
      </div>

      <dl className="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div className="rounded-md border border-border bg-muted/50 p-3">
          <dt className="text-xs font-medium text-muted-foreground">{t('backup.lastSuccessLabel')}</dt>
          <dd data-testid="backup-last-success" className="mt-1 text-sm font-semibold">
            {status?.lastSuccessAt ? formatLocalTimestamp(status.lastSuccessAt, locale, timeZone) : t('backup.never')}
          </dd>
        </div>
        <div className="rounded-md border border-border bg-muted/50 p-3">
          <dt className="text-xs font-medium text-muted-foreground">{t('backup.lastAttemptLabel')}</dt>
          <dd data-testid="backup-last-attempt" className="mt-1 text-sm font-semibold">
            {status?.lastAttemptOutcome ? t(`backup.outcome.${status.lastAttemptOutcome}`) : t('backup.never')}
            {status?.lastAttemptAt && (
              <span className="block text-xs font-normal text-muted-foreground">
                {formatLocalTimestamp(status.lastAttemptAt, locale, timeZone)}
              </span>
            )}
          </dd>
        </div>
      </dl>

      <div className="space-y-2">
        <label htmlFor="backup-target-input" className="block text-sm font-medium">
          {t('backup.targetLabel')}
        </label>
        <input
          id="backup-target-input"
          data-testid="backup-target-input"
          type="text"
          dir="ltr"
          value={customPath}
          disabled={busy}
          onChange={(event) => onCustomPathChange(event.target.value)}
          placeholder={status?.defaultTarget ?? t('backup.targetPlaceholder')}
          className="w-full rounded-md border border-border bg-background px-3 py-1.5 text-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
        />
        <p className="text-xs text-muted-foreground">{t('backup.pickerNote')}</p>
        {activeTarget && (
          <p className="text-xs text-muted-foreground">
            {t('backup.activeTarget')}: <span dir="ltr">{activeTarget}</span>
          </p>
        )}
      </div>

      {sameDisk && (
        <p
          role="note"
          data-testid="backup-same-disk-warning"
          className="rounded-md border border-border bg-muted/50 p-3 text-sm"
        >
          {t('backup.sameDiskWarning')}
        </p>
      )}

      {targetInfo && !targetInfo.writable && (
        <p role="alert" data-testid="backup-target-not-writable" className="text-sm font-medium">
          {t('backup.errors.backup_target_unavailable')}
        </p>
      )}

      <div className="space-y-3 rounded-md border border-border bg-muted/30 p-3" data-testid="backup-automatic-section">
        <h4 className="text-sm font-semibold">{t('backup.automatic.title')}</h4>
        <dl className="grid grid-cols-1 gap-3 sm:grid-cols-3">
          <div>
            <dt className="text-xs font-medium text-muted-foreground">{t('backup.automatic.scheduleLabel')}</dt>
            <dd data-testid="backup-automatic-schedule" className="mt-1 text-sm font-semibold">
              {status?.automaticSchedule === 'completed_today'
                ? t('backup.automatic.completedToday')
                : t('backup.automatic.due')}
            </dd>
          </div>
          <div>
            <dt className="text-xs font-medium text-muted-foreground">{t('backup.automatic.lastSuccessLabel')}</dt>
            <dd data-testid="backup-automatic-last-success" className="mt-1 text-sm font-semibold">
              {status?.lastAutomaticSuccessAt
                ? formatLocalTimestamp(status.lastAutomaticSuccessAt, locale, timeZone)
                : t('backup.never')}
            </dd>
          </div>
          <div>
            <dt className="text-xs font-medium text-muted-foreground">{t('backup.automatic.retentionLabel')}</dt>
            <dd data-testid="backup-automatic-retention" className="mt-1 text-sm font-semibold">
              {status
                ? t('backup.automatic.retentionValue', {
                    retained: formatNumber(status.automaticRetainedCopies, locale),
                    limit: formatNumber(status.automaticRetentionCount, locale),
                  })
                : t('backup.never')}
            </dd>
          </div>
        </dl>
        {status && (
          <p className="text-xs text-muted-foreground" data-testid="backup-automatic-target">
            {t('backup.automatic.targetLabel')}: <span dir="ltr">{status.automaticEffectiveTarget}</span>
          </p>
        )}
        {status && !status.automaticTargetAvailable && (
          <p role="alert" data-testid="backup-automatic-target-unavailable" className="text-sm font-medium">
            {t('backup.automatic.targetUnavailable')}
          </p>
        )}
        {status?.lastAutomaticAttemptOutcome === 'failure' && (
          <p role="alert" data-testid="backup-automatic-last-failure" className="text-sm font-medium">
            {t('backup.automatic.lastAttemptFailed')}
          </p>
        )}
        <div className="flex flex-wrap gap-2">
          {onRunAutomatic && (
            <Button data-testid="backup-automatic-run" variant="outline" disabled={busy} onClick={onRunAutomatic}>
              {t('backup.automatic.runNow')}
            </Button>
          )}
          {onSaveAutomaticTarget && customPath.trim().length > 0 && (
            <Button
              data-testid="backup-automatic-save-target"
              variant="outline"
              disabled={busy}
              onClick={onSaveAutomaticTarget}
            >
              {t('backup.automatic.saveTarget')}
            </Button>
          )}
          {onResetAutomaticTarget && status?.automaticTarget && (
            <Button
              data-testid="backup-automatic-reset-target"
              variant="ghost"
              disabled={busy}
              onClick={onResetAutomaticTarget}
            >
              {t('backup.automatic.resetTarget')}
            </Button>
          )}
        </div>
        {autoNotice && !busy && (
          <p role="status" data-testid="backup-automatic-notice" className="text-sm">
            {t(`backup.automatic.${autoNotice}`)}
          </p>
        )}
      </div>

      <div className="flex flex-wrap gap-2">
        <Button data-testid="backup-create" disabled={busy} onClick={onCreate}>
          {busy ? t('backup.working') : t('backup.createManual')}
        </Button>
        <Button data-testid="backup-inspect" variant="outline" disabled={busy} onClick={onInspect}>
          {t('backup.checkTarget')}
        </Button>
        {customPath.trim().length > 0 && (
          <Button data-testid="backup-use-default" variant="ghost" disabled={busy} onClick={onUseDefault}>
            {t('backup.useDefault')}
          </Button>
        )}
      </div>

      {stage && (
        <p role="status" data-testid="backup-progress" className="text-sm">
          {t(`backup.stages.${stage}`)}
        </p>
      )}

      {lastCreated && !busy && (
        <p role="status" data-testid="backup-created" className="text-sm">
          {t('backup.createdSummary', {
            size: formatNumber(lastCreated.sizeBytes, locale),
          })}{' '}
          <span dir="ltr">{lastCreated.fileName}</span>
        </p>
      )}

      {error && !busy && (
        <p role="alert" data-testid="backup-error" className="text-sm font-medium">
          {t(`backup.errors.${error}`)}
        </p>
      )}
    </section>
  );
}
