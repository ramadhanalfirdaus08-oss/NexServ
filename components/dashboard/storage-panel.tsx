'use client'

import { Database } from 'lucide-react'
import { Donut } from '@/components/shared/donut'
import { Panel, PanelHeader } from '@/components/shared/panel'
import type { Tone } from '@/components/shared/tone'
import { toneVar } from '@/components/shared/tone'
import { useStorage } from '@/hooks/use-nexserv'
import type { StorageCategory } from '@/lib/api/types'
import { formatBytes } from '@/lib/format'

export const categoryTone: Record<StorageCategory['id'], Tone> = {
  photos: 'violet',
  videos: 'primary',
  documents: 'cyan',
  apps: 'success',
  other: 'muted',
}

export function StoragePanel() {
  const { data: s } = useStorage()
  const pct = s ? (s.usedBytes / s.totalBytes) * 100 : 0

  return (
    <Panel>
      <PanelHeader icon={Database} tone="violet" title="Storage" href="/files" linkLabel="View details" />
      {s ? (
        <div className="flex flex-1 flex-col gap-6 px-5 pt-6 pb-5">
          <div className="flex flex-col items-center gap-6 sm:flex-row sm:justify-center xl:justify-between">
            <Donut
              label={`${pct.toFixed(1)}% of storage used`}
              total={s.totalBytes}
              segments={s.categories.map((c) => ({ id: c.id, value: c.bytes, tone: categoryTone[c.id] }))}
            >
              <span className="text-3xl font-semibold tabular-nums tracking-tight">{pct.toFixed(1)}%</span>
              <span className="text-sm text-muted-foreground">Used</span>
            </Donut>

            <dl className="grid w-full max-w-56 grid-cols-[1fr_auto] gap-x-6 gap-y-3 text-sm">
              <dt className="flex items-center gap-2 text-muted-foreground">
                <span className="size-2.5 rounded-full bg-violet" aria-hidden="true" />
                Used
              </dt>
              <dd className="text-right font-medium tabular-nums">{formatBytes(s.usedBytes)}</dd>
              <dt className="flex items-center gap-2 text-muted-foreground">
                <span className="size-2.5 rounded-full bg-foreground/15" aria-hidden="true" />
                Free
              </dt>
              <dd className="text-right font-medium tabular-nums">{formatBytes(s.freeBytes)}</dd>
              <dt className="flex items-center gap-2 border-t border-border pt-3 text-muted-foreground">Total</dt>
              <dd className="border-t border-border pt-3 text-right font-medium tabular-nums">{formatBytes(s.totalBytes)}</dd>
            </dl>
          </div>

          <div>
            <div className="flex h-2 w-full gap-0.5 overflow-hidden rounded-full bg-foreground/8" aria-hidden="true">
              {s.categories.map((c) => (
                <div key={c.id} style={{ width: `${(c.bytes / s.totalBytes) * 100}%`, background: toneVar[categoryTone[c.id]] }} />
              ))}
            </div>
            <ul className="mt-3 flex flex-wrap gap-x-4 gap-y-1.5 text-xs text-muted-foreground">
              {s.categories.map((c) => (
                <li key={c.id} className="flex items-center gap-1.5">
                  <span className="size-2 rounded-full" style={{ background: toneVar[categoryTone[c.id]] }} aria-hidden="true" />
                  {c.label} <span className="tabular-nums text-foreground/80">{formatBytes(c.bytes)}</span>
                </li>
              ))}
            </ul>
          </div>
        </div>
      ) : (
        <div className="m-5 h-56 animate-pulse rounded-lg bg-muted" />
      )}
    </Panel>
  )
}
