import { useHealth } from '@/hooks/useHealth';

/** Status API + database secara langsung, dibaca dari GET /api/health. */
export function SystemStatus() {
  const { data, isPending, isError } = useHealth();

  let label = 'Checking API…';
  let tone = 'bg-ink-600';
  if (isError) {
    label = 'API unreachable';
    tone = 'bg-seat-occupied';
  } else if (data) {
    label =
      data.database === 'up'
        ? `API online · database up · ${data.instance}`
        : `API online · database down · ${data.instance}`;
    tone = data.database === 'up' ? 'bg-seat-available' : 'bg-seat-reserved';
  }

  return (
    <p className="inline-flex items-center gap-2 text-xs text-mist-400" role="status" aria-live="polite">
      <span className={`size-2 rounded-full ${tone} ${isPending ? 'animate-pulse' : ''}`} aria-hidden />
      {label}
    </p>
  );
}
