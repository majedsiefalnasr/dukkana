import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from './ui/button';
import {
  confirmDatabase,
  initializeDatabase,
  loadDatabaseStatus,
  loadRecoveryKey,
  type DatabaseStatus,
} from '../lib/database-status';

export function DatabaseSetup() {
  const [status, setStatus] = useState<DatabaseStatus>({ state: 'loading' });
  const [key, setKey] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    let active = true;
    void loadDatabaseStatus().then((result) => {
      if (active) setStatus(result);
    });
    return () => {
      active = false;
    };
  }, []);
  async function update(operation: () => Promise<DatabaseStatus>) {
    setBusy(true);
    setKey(null);
    setSaved(false);
    setStatus(await operation());
    setBusy(false);
  }
  async function reveal() {
    setBusy(true);
    const value = await loadRecoveryKey();
    if (value) setKey(value);
    else setStatus({ state: 'recovery_required', reason: 'operation_failed' });
    setBusy(false);
  }
  return (
    <DatabaseSetupView
      status={status}
      recoveryKey={key}
      saved={saved}
      busy={busy}
      onSaved={setSaved}
      onReveal={() => void reveal()}
      onInitialize={() => void update(initializeDatabase)}
      onConfirm={() => void update(() => confirmDatabase(saved))}
      onRetry={() => void update(loadDatabaseStatus)}
    />
  );
}

interface DatabaseSetupViewProps {
  status: DatabaseStatus;
  recoveryKey: string | null;
  saved: boolean;
  busy: boolean;
  onSaved: (saved: boolean) => void;
  onReveal: () => void;
  onInitialize: () => void;
  onConfirm: () => void;
  onRetry: () => void;
}

export function DatabaseSetupView({
  status,
  recoveryKey: key,
  saved,
  busy,
  onSaved,
  onReveal,
  onInitialize,
  onConfirm,
  onRetry,
}: DatabaseSetupViewProps) {
  const { t } = useTranslation();
  return (
    <section className="mt-6 space-y-3 rounded-md border border-border p-4" aria-labelledby="database-heading">
      <h3 id="database-heading" className="font-semibold">
        {t('database.label')}
      </h3>
      <p role="status">{t(`database.${status.state}`)}</p>
      <p className="text-sm text-muted-foreground">{t('database.trust')}</p>
      {status.state === 'setup_required' && (
        <div className="space-y-2">
          <Button disabled={busy} onClick={onInitialize}>
            {t('database.initialize')}
          </Button>
          <p className="text-sm">{t('database.restorePending')}</p>
        </div>
      )}
      {status.state === 'confirmation_required' && (
        <div className="space-y-3">
          <p>{t('database.lossRisk')}</p>
          {key === null ? (
            <Button disabled={busy} onClick={onReveal}>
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
              <label className="flex items-start gap-2">
                <input
                  type="checkbox"
                  checked={saved}
                  disabled={busy}
                  onChange={(event) => onSaved(event.target.checked)}
                />
                {t('database.saved')}
              </label>
              <Button disabled={!saved || busy} onClick={onConfirm}>
                {t('database.confirm')}
              </Button>
            </>
          )}
        </div>
      )}
      {status.state === 'ready' && (
        <p>
          {t('database.schema')} <span dir="ltr">{status.schemaVersion}</span>
        </p>
      )}
      {status.state === 'recovery_required' && (
        <div className="space-y-2">
          <p role="alert">{t(`database.errors.${status.reason}`)}</p>
          <Button disabled={busy} onClick={onRetry}>
            {t('database.retry')}
          </Button>
        </div>
      )}
    </section>
  );
}
