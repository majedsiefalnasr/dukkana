import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from './ui/button';
import {
  createManualBackup,
  formatLocalTimestamp,
  inspectBackupTarget,
  loadBackupStatus,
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
    void subscribeBackupProgress((nextStage) => {
      if (active) setStage(nextStage);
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
      onCustomPathChange={(value) => {
        setCustomPath(value);
        setTargetInfo(null);
      }}
      onUseDefault={() => {
        setCustomPath('');
        setTargetInfo(null);
        setError(null);
      }}
      onInspect={() => void handleInspect()}
      onCreate={() => void handleCreate()}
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
  timeZone?: string;
  onCustomPathChange: (value: string) => void;
  onUseDefault: () => void;
  onInspect: () => void;
  onCreate: () => void;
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
  timeZone,
  onCustomPathChange,
  onUseDefault,
  onInspect,
  onCreate,
}: BackupPanelViewProps) {
  const { t } = useTranslation();
  const sameDisk = targetInfo ? targetInfo.sameDisk : (status?.defaultSameDisk ?? false);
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
