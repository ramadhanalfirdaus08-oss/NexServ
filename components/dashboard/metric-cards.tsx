'use client'

import { ArrowDown, ArrowUp, ArrowUpDown, Cpu, Database, MemoryStick, type LucideIcon } from 'lucide-react'
import { IconTile } from '@/components/shared/icon-tile'
import { Sparkline } from '@/components/shared/sparkline'
import type { Tone } from '@/components/shared/tone'
import { useLiveMetrics } from '@/hooks/use-nexserv'
import { formatBytes, formatPercent, formatRate } from '@/lib/format'

interface MetricCardProps {
  icon: LucideIcon
  tone: Tone
  label: string
  value: React.ReactNode
  detail?: React.ReactNode
  history: number[]
  min?: number
  max?: number
}

function MetricCard({ icon, tone, label, value, detail, history, min, max }: MetricCardProps) {
  return (
    <article className="glass relative flex min-h-36 flex-col overflow-hidden rounded-xl">
      <div className="flex items-start gap-3.5 px-5 pt-5">
        <IconTile icon={icon} tone={tone} size="lg" />
        <div className="min-w-0">
          <h3 className="text-sm text-muted-foreground">{label}</h3>
          <div className="mt-1 text-2xl font-semibold tabular-nums tracking-tight">{value}</div>
          {detail && <div className="mt-0.5 text-xs text-muted-foreground">{detail}</div>}
        </div>
      </div>
      <Sparkline values={history} tone={tone} min={min} max={max} className="mt-auto h-14 w-full" />
    </article>
  )
}

function Skeleton() {
  return <div className="glass h-36 animate-pulse rounded-xl" />
}

export function MetricCards() {
  const { data: m } = useLiveMetrics()

  if (!m) {
    return (
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
        {Array.from({ length: 4 }, (_, i) => (
          <Skeleton key={i} />
        ))}
      </div>
    )
  }

  return (
    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4" aria-live="off">
      <MetricCard icon={Cpu} tone="success" label="CPU Usage" value={formatPercent(m.cpuPercent)} detail="8 cores · Tensor G2" history={m.history.cpu} min={0} max={50} />
      <MetricCard
        icon={MemoryStick}
        tone="primary"
        label="RAM Usage"
        value={formatPercent(m.ramPercent)}
        detail={`${formatBytes(m.ramUsedBytes)} of ${formatBytes(m.ramTotalBytes, 0)}`}
        history={m.history.ram}
      />
      <MetricCard icon={Database} tone="violet" label="Storage Used" value={formatPercent(m.storagePercent)} detail="Internal + SD card" history={m.history.storage} />
      <MetricCard
        icon={ArrowUpDown}
        tone="cyan"
        label="Network Activity"
        value={
          <span className="flex flex-col text-lg leading-snug">
            <span className="flex items-center gap-1.5">
              <ArrowUp className="size-4 text-cyan" aria-label="Upload" />
              {formatRate(m.uploadBytesPerSec)}
            </span>
            <span className="flex items-center gap-1.5 text-muted-foreground">
              <ArrowDown className="size-4" aria-label="Download" />
              {formatRate(m.downloadBytesPerSec)}
            </span>
          </span>
        }
        history={m.history.upload}
      />
    </div>
  )
}
