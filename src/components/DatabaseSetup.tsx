import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { BackupPanel } from './BackupPanel';
import { RestorePanel } from './RestorePanel';
import { Button } from './ui/button';
import {
  applyCurrentDatabaseReply,
  confirmDatabase,
  initializeDatabase,
  loadDatabaseStatus,
  loadRecoveryKey,
  requestRecoveryKeyRedisplay,
  restoreMode,
  type DatabaseStatus,
  type RecoveryKeyRedisplay,
} from '../lib/database-status';

export function DatabaseSetup() {
  const [status, setStatus] = useState<DatabaseStatus>({ state: 'loading' });
  const [key, setKey] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const [busy, setBusy] = useState(false);
  const [redisplay, setRedisplay] = useState<RecoveryKeyRedisplay | null>(null);
  const request = useRef(0);
  const [restoring, setRestoring] = useState(false);
  useEffect(() => {
    const ticket = ++request.current;
    void loadDatabaseStatus().then((result) => {
      if (ticket === request.current) setStatus(result);
    });
    return () => {
      request.current++;
    };
  }, []);
  function hide() {
    request.current++;
    setKey(null);
    setSaved(false);
    setBusy(false);
  }
  async function update(operation: () => Promise<DatabaseStatus>) {
    const ticket = ++request.current;
    setBusy(true);
    setKey(null);
    setSaved(false);
    const result = await operation();
    if (ticket !== request.current) return;
    setStatus(result);
    setBusy(false);
  }
  async function reveal() {
    setBusy(true);
    await applyCurrentDatabaseReply(request, loadRecoveryKey(), (value) => {
      if (value) setKey(value);
      else setStatus({ state: 'recovery_required', reason: 'operation_failed' });
      setBusy(false);
    });
  }
  async function requestRedisplay() {
    setBusy(true);
    await applyCurrentDatabaseReply(request, requestRecoveryKeyRedisplay(), (result) => {
      setRedisplay(result);
      setBusy(false);
    });
  }
  const mode = restoreMode(status);
  // Recovery diagnostics stay visible beside the exceptional Restore form.
  const exceptional = mode === 'exceptional';
  return (
    <>
      <DatabaseSetupView
        status={status}
        recoveryKey={key}
        saved={saved}
        busy={busy || (restoring && !exceptional)}
        retryDisabled={restoring}
        redisplay={redisplay}
        onSaved={setSaved}
        onHide={hide}
        onReveal={() => void reveal()}
        onInitialize={() => void update(initializeDatabase)}
        onConfirm={() => void update(() => confirmDatabase(saved))}
        onRetry={() => void update(loadDatabaseStatus)}
        onRequestRedisplay={() => void requestRedisplay()}
      />
      {mode !== null && !busy && (
        <RestorePanel
          existing={mode === 'existing'}
          exceptional={exceptional}
          open={restoring}
          onOpen={() => setRestoring(true)}
          onCancel={() => setRestoring(false)}
          onRestored={(result) => {
            setStatus(result);
            setRedisplay(null);
            setRestoring(false);
          }}
        />
      )}
      {status.state === 'ready' && !restoring && <BackupPanel />}
    </>
  );
}

interface DatabaseSetupViewProps {
  status: DatabaseStatus;
  recoveryKey: string | null;
  saved: boolean;
  busy: boolean;
  retryDisabled?: boolean;
  redisplay: RecoveryKeyRedisplay | null;
  onSaved: (saved: boolean) => void;
  onHide: () => void;
  onReveal: () => void;
  onInitialize: () => void;
  onConfirm: () => void;
  onRetry: () => void;
  onRequestRedisplay: () => void;
}

export function DatabaseSetupView({
  status,
  recoveryKey: key,
  saved,
  busy,
  retryDisabled = false,
  redisplay,
  onSaved,
  onHide,
  onReveal,
  onInitialize,
  onConfirm,
  onRetry,
  onRequestRedisplay,
}: DatabaseSetupViewProps) {
  const { t } = useTranslation();
  return (
    <section
      className="mt-6 space-y-3 rounded-md border border-border p-4"
      aria-labelledby="database-heading"
      data-testid="database-setup"
      data-state={status.state}
      data-database-id={status.state === 'ready' ? status.databaseId : undefined}
      aria-busy={busy}
    >
      <h3 id="database-heading" className="font-semibold">
        {t('database.label')}
      </h3>
      <p role="status">{t(busy ? 'database.pending' : `database.${status.state}`)}</p>
      <p className="text-sm text-muted-foreground">{t('database.trust')}</p>
      <p className="text-sm text-muted-foreground">{t('database.auditTrust')}</p>
      {!busy && status.state === 'setup_required' && (
        <div className="space-y-2">
          <Button data-testid="database-initialize" disabled={busy} onClick={onInitialize}>
            {t('database.initialize')}
          </Button>
        </div>
      )}
      {!busy && status.state === 'confirmation_required' && (
        <div className="space-y-3">
          <p>{t('database.lossRisk')}</p>
          {key === null ? (
            <Button data-testid="database-reveal" disabled={busy} onClick={onReveal}>
              {t('database.showKey')}
            </Button>
          ) : (
            <>
              <code
                dir="ltr"
                className="block break-all select-all rounded border border-border p-3"
                data-testid="recovery-key"
              >
                {key}
              </code>
              <Button data-testid="database-hide" variant="outline" onClick={onHide}>
                {t('database.hideKey')}
              </Button>
              <label className="flex items-start gap-2">
                <input
                  data-testid="database-saved"
                  type="checkbox"
                  checked={saved}
                  disabled={busy}
                  onChange={(event) => onSaved(event.target.checked)}
                />
                {t('database.saved')}
              </label>
              <Button data-testid="database-confirm" disabled={!saved || busy} onClick={onConfirm}>
                {t('database.confirm')}
              </Button>
            </>
          )}
        </div>
      )}
      {status.state === 'ready' && (
        <div className="space-y-2">
          <p>
            {t('database.schema')} <span dir="ltr">{status.schemaVersion}</span>
          </p>
          <p className="text-sm">{t('database.oldBackups')}</p>
          {redisplay !== 'verification_unavailable' && (
            <Button data-testid="recovery-key-redisplay" variant="outline" disabled={busy} onClick={onRequestRedisplay}>
              {t('database.lostKey')}
            </Button>
          )}
          {!busy && redisplay !== null && (
            <p role="alert" data-testid="recovery-key-redisplay-result">
              {t(`database.redisplay.${redisplay}`)}
            </p>
          )}
        </div>
      )}
      {!busy && status.state === 'recovery_required' && (
        <div className="space-y-2">
          <p role="alert">{t(`database.errors.${status.reason}`)}</p>
          <p className="text-sm text-muted-foreground">{t('database.recoveryGuidance')}</p>
          <p className="text-sm text-muted-foreground" data-testid="database-diagnostic">
            {t('database.diagnosticCode')} <code dir="ltr">{status.reason}</code>
          </p>
          <Button disabled={busy || retryDisabled} onClick={onRetry}>
            {t('database.retry')}
          </Button>
        </div>
      )}
    </section>
  );
}
