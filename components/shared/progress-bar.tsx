import { cn } from '@/lib/utils'

export function ProgressBar({
  value,
  label,
  className,
  barClassName = 'bg-primary',
}: {
  value: number
  label: string
  className?: string
  barClassName?: string
}) {
  const pct = Math.min(100, Math.max(0, value))
  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuenow={Math.round(pct)}
      aria-valuemin={0}
      aria-valuemax={100}
      className={cn('h-1.5 w-full overflow-hidden rounded-full bg-foreground/8', className)}
    >
      <div className={cn('h-full rounded-full transition-[width] duration-500', barClassName)} style={{ width: `${pct}%` }} />
    </div>
  )
}
