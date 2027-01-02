import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { restoreBackup, type DatabaseStatus } from '../lib/database-status';
import { Button } from './ui/button';

export function RestorePanel({
  existing,
  exceptional = false,
  open,
  onOpen,
  onCancel,
  onRestored,
}: {
  existing: boolean;
  exceptional?: boolean;
  open: boolean;
  onOpen: () => void;
  onCancel: () => void;
  onRestored: (status: DatabaseStatus) => void;
}) {
  const { t } = useTranslation();
  const [confirmed, setConfirmed] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [archive, setArchive] = useState('');
  const [target, setTarget] = useState('');
  const key = useRef<HTMLInputElement>(null);
  const request = useRef(0);
  useEffect(() => {
    const input = key.current;
    return () => {
      request.current++;
      if (input) input.value = '';
    };
  }, [open]);
  const replaces = existing || exceptional;
  function clear() {
    if (key.current) key.current.value = '';
    setConfirmed(false);
    setArchive('');
    setTarget('');
    setError(null);
  }
  async function submit() {
    if (!key.current || !key.current.value || !archive.trim() || (replaces && !confirmed) || busy) return;
    const ticket = ++request.current;
    setBusy(true);
    setError(null);
    const pending = restoreBackup(archive.trim(), key.current.value, confirmed, target.trim() || null);
    key.current.value = '';
    const result = await pending;
    if (ticket !== request.current) return;
    setBusy(false);
    if (result.state === 'ready') {
      clear();
      onRestored(result);
    } else {
      setError(result.state === 'recovery_required' ? result.reason : 'operation_failed');
    }
  }
  return (
    <section
      data-testid="restore-panel"
      className="mt-6 space-y-3 rounded-md border border-border p-4"
      aria-busy={busy}
    >
      <h3 className="font-semibold">{t('database.restore.title')}</h3>
      {!open ? (
        <Button data-testid="restore-open" variant="outline" onClick={onOpen}>
          {t('database.restore.title')}
        </Button>
      ) : (
        <form
          className="space-y-3"
          onSubmit={(event) => {
            event.preventDefault();
            void submit();
          }}
        >
          {replaces && (
            <p role="alert">{t(exceptional ? 'database.restore.exceptionalWarning' : 'database.restore.warning')}</p>
          )}
          <label className="block">
            {t('database.restore.archive')}
            <input
              className="block w-full rounded border border-border bg-background p-2"
              dir="ltr"
              required
              value={archive}
              data-testid="restore-archive"
              disabled={busy}
              onChange={(e) => setArchive(e.target.value)}
            />
          </label>
          <label className="block">
            {t('database.restore.key')}
            <input
              ref={key}
              data-testid="restore-key"
              className="block w-full rounded border border-border bg-background p-2"
              dir="ltr"
              type="password"
              autoComplete="off"
              required
              disabled={busy}
            />
          </label>
          {replaces && (
            <>
              <label className="block">
                {t(exceptional ? 'database.restore.preservationTarget' : 'database.restore.target')}
                <input
                  className="block w-full rounded border border-border bg-background p-2"
                  dir="ltr"
                  value={target}
                  disabled={busy}
                  onChange={(e) => setTarget(e.target.value)}
                />
              </label>
              <label className="flex items-start gap-2">
                <input
                  type="checkbox"
                  checked={confirmed}
                  data-testid="restore-confirm"
                  disabled={busy}
                  onChange={(e) => setConfirmed(e.target.checked)}
                />
                {t(exceptional ? 'database.restore.exceptionalConfirm' : 'database.restore.confirm')}
              </label>
            </>
          )}
          {error && <p role="alert">{t(`database.errors.${error}`)}</p>}
          {busy && <p role="status">{t('database.restore.pending')}</p>}
          <Button data-testid="restore-submit" type="submit" disabled={busy || (replaces && !confirmed)}>
            {t('database.restore.title')}
          </Button>
          <Button
            data-testid="restore-cancel"
            type="button"
            variant="outline"
            disabled={busy}
            onClick={() => {
              clear();
              onCancel();
            }}
          >
            {t('database.restore.cancel')}
          </Button>
        </form>
      )}
    </section>
  );
}
