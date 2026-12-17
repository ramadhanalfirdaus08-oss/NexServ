import { cn } from '@/lib/utils'

type Status = 'online' | 'idle' | 'offline' | 'degraded' | 'connected' | 'limited' | 'disconnected'

const styles: Record<Status, { dot: string; badge: string; label: string }> = {
  online: { dot: 'bg-success', badge: 'bg-success/10 text-success ring-success/20', label: 'Online' },
  connected: { dot: 'bg-success', badge: 'bg-success/10 text-success ring-success/20', label: 'Connected' },
  idle: { dot: 'bg-warning', badge: 'bg-warning/10 text-warning ring-warning/20', label: 'Idle' },
  limited: { dot: 'bg-warning', badge: 'bg-warning/10 text-warning ring-warning/20', label: 'Limited' },
  degraded: { dot: 'bg-warning', badge: 'bg-warning/10 text-warning ring-warning/20', label: 'Degraded' },
  offline: { dot: 'bg-muted-foreground', badge: 'bg-muted text-muted-foreground ring-border', label: 'Offline' },
  disconnected: { dot: 'bg-destructive', badge: 'bg-destructive/10 text-destructive ring-destructive/20', label: 'Disconnected' },
}

export function StatusDot({ status, pulse, className }: { status: Status; pulse?: boolean; className?: string }) {
  const s = styles[status]
  return (
    <span className={cn('relative inline-flex size-2 shrink-0', className)} aria-hidden="true">
      {pulse && <span className={cn('absolute inset-0 animate-ping rounded-full opacity-60', s.dot)} />}
      <span className={cn('relative inline-flex size-2 rounded-full', s.dot)} />
    </span>
  )
}

export function StatusBadge({ status, label, className }: { status: Status; label?: string; className?: string }) {
  const s = styles[status]
  return (
    <span
      className={cn(
        'inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-medium ring-1 ring-inset',
        s.badge,
        className,
      )}
    >
      <StatusDot status={status} />
      {label ?? s.label}
    </span>
  )
}
