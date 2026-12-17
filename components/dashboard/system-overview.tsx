'use client'

import { useState } from 'react'
import { Activity } from 'lucide-react'
import { AreaChart } from '@/components/shared/area-chart'
import { Panel, PanelHeader } from '@/components/shared/panel'
import { SegmentedControl } from '@/components/shared/segmented-control'
import { usePerformance } from '@/hooks/use-nexserv'
import type { PerformanceRange } from '@/lib/api/types'

const ranges = [
  { value: '1h', label: '1h', ariaLabel: 'Last hour' },
  { value: '6h', label: '6h', ariaLabel: 'Last 6 hours' },
  { value: '24h', label: '24h', ariaLabel: 'Last 24 hours' },
  { value: '7d', label: '7d', ariaLabel: 'Last 7 days' },
] as const

function tickFormatter(range: PerformanceRange) {
  return (iso: string) => {
    const d = new Date(iso)
    if (range === '7d') return d.toLocaleDateString('en', { weekday: 'short' })
    return d.toLocaleTimeString('en', { hour: '2-digit', minute: '2-digit', hour12: false })
  }
}

export function SystemOverview() {
  const [range, setRange] = useState<PerformanceRange>('24h')
  const { data } = usePerformance(range)

  return (
    <Panel className="min-h-80">
      <PanelHeader
        icon={Activity}
        title="System Overview"
        description="CPU and memory load"
        action={
          <div className="flex items-center gap-4">
            <div className="hidden items-center gap-4 text-xs text-muted-foreground md:flex">
              <span className="flex items-center gap-1.5">
                <span className="size-2 rounded-full bg-primary" /> RAM
              </span>
              <span className="flex items-center gap-1.5">
                <span className="size-2 rounded-full bg-violet" /> CPU
              </span>
            </div>
            <SegmentedControl label="Time range" options={ranges} value={range} onChange={setRange} />
          </div>
        }
      />
      <div className="flex-1 px-5 pt-6 pb-5">
        {data ? (
          <AreaChart
            className="h-60"
            ariaLabel={`CPU and RAM usage over the ${ranges.find((r) => r.value === range)?.ariaLabel.toLowerCase()}`}
            labels={data.map((p) => p.timestamp)}
            series={[
              { key: 'ram', label: 'RAM', tone: 'primary', values: data.map((p) => p.ram) },
              { key: 'cpu', label: 'CPU', tone: 'violet', values: data.map((p) => p.cpu) },
            ]}
            formatTick={tickFormatter(range)}
            formatTooltipLabel={(iso) =>
              new Date(iso).toLocaleString('en', { weekday: 'short', hour: '2-digit', minute: '2-digit', hour12: false })
            }
          />
        ) : (
          <div className="h-60 animate-pulse rounded-lg bg-muted" />
        )}
      </div>
    </Panel>
  )
}
