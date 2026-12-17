'use client'

import { useId, useRef, useState } from 'react'
import { smoothPath, toPoints } from '@/lib/chart'
import { cn } from '@/lib/utils'
import { toneVar, type Tone } from './tone'

export interface ChartSeries {
  key: string
  label: string
  tone: Tone
  values: number[]
}

interface AreaChartProps {
  series: ChartSeries[]
  labels: string[]
  formatTick: (label: string) => string
  formatTooltipLabel: (label: string) => string
  yTicks?: number[]
  tickCount?: number
  className?: string
  ariaLabel: string
}

const W = 800
const H = 240

export function AreaChart({
  series,
  labels,
  formatTick,
  formatTooltipLabel,
  yTicks = [100, 75, 50, 25, 0],
  tickCount = 6,
  className,
  ariaLabel,
}: AreaChartProps) {
  const id = useId()
  const plotRef = useRef<HTMLDivElement>(null)
  const [hover, setHover] = useState<number | null>(null)
  const count = labels.length

  const tickIdx = Array.from({ length: tickCount }, (_, i) => Math.round((i * (count - 1)) / tickCount))

  function handleMove(e: React.PointerEvent<HTMLDivElement>) {
    const rect = plotRef.current?.getBoundingClientRect()
    if (!rect || count < 2) return
    const ratio = Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width))
    setHover(Math.round(ratio * (count - 1)))
  }

  const hoverX = hover !== null && count > 1 ? (hover / (count - 1)) * 100 : 0

  return (
    <div className={cn('flex flex-col', className)}>
      <div className="flex min-h-0 flex-1 gap-3">
        <div className="flex flex-col justify-between pb-6 text-right font-mono text-[11px] text-muted-foreground" aria-hidden="true">
          {yTicks.map((t) => (
            <span key={t} className="-translate-y-1/2 first:translate-y-0 last:translate-y-0">
              {t}%
            </span>
          ))}
        </div>

        <div className="flex min-w-0 flex-1 flex-col">
          <div
            ref={plotRef}
            role="img"
            aria-label={ariaLabel}
            className="relative min-h-0 flex-1 touch-none"
            onPointerMove={handleMove}
            onPointerLeave={() => setHover(null)}
          >
            {yTicks.map((t, i) => (
              <div
                key={t}
                className="pointer-events-none absolute inset-x-0 border-t border-dashed border-foreground/[0.06]"
                style={{ top: `${(i / (yTicks.length - 1)) * 100}%` }}
              />
            ))}
            {tickIdx.map((i) => (
              <div
                key={i}
                className="pointer-events-none absolute inset-y-0 border-l border-foreground/[0.04]"
                style={{ left: `${(i / (count - 1)) * 100}%` }}
              />
            ))}

            <svg viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none" className="absolute inset-0 size-full overflow-visible">
              <defs>
                {series.map((s) => (
                  <linearGradient key={s.key} id={`${id}-${s.key}`} x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stopColor={toneVar[s.tone]} stopOpacity="0.22" />
                    <stop offset="100%" stopColor={toneVar[s.tone]} stopOpacity="0" />
                  </linearGradient>
                ))}
              </defs>
              {series.map((s) => {
                const line = smoothPath(toPoints(s.values, W, H, 0, 100, 0))
                return (
                  <g key={s.key}>
                    <path d={`${line} L${W},${H} L0,${H} Z`} fill={`url(#${id}-${s.key})`} />
                    <path d={line} fill="none" stroke={toneVar[s.tone]} strokeWidth="2" vectorEffect="non-scaling-stroke" />
                  </g>
                )
              })}
            </svg>

            {hover !== null && (
              <>
                <div className="pointer-events-none absolute inset-y-0 w-px bg-foreground/25" style={{ left: `${hoverX}%` }} />
                {series.map((s) => (
                  <span
                    key={s.key}
                    className="pointer-events-none absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2 ring-background"
                    style={{ left: `${hoverX}%`, top: `${100 - s.values[hover]}%`, background: toneVar[s.tone] }}
                  />
                ))}
                <div
                  className={cn(
                    'pointer-events-none absolute top-2 z-10 min-w-36 rounded-lg border border-border bg-popover/95 px-3 py-2 text-xs shadow-xl backdrop-blur',
                    hoverX > 60 ? '-translate-x-[calc(100%+12px)]' : 'translate-x-3',
                  )}
                  style={{ left: `${hoverX}%` }}
                >
                  <p className="mb-1.5 font-medium text-muted-foreground">{formatTooltipLabel(labels[hover])}</p>
                  {series.map((s) => (
                    <p key={s.key} className="flex items-center justify-between gap-4">
                      <span className="flex items-center gap-1.5">
                        <span className="size-2 rounded-full" style={{ background: toneVar[s.tone] }} />
                        {s.label}
                      </span>
                      <span className="font-mono font-medium">{s.values[hover].toFixed(1)}%</span>
                    </p>
                  ))}
                </div>
              </>
            )}
          </div>

          <div className="relative mt-2 h-4 font-mono text-[11px] text-muted-foreground" aria-hidden="true">
            {tickIdx.map((i) => (
              <span key={i} className="absolute" style={{ left: `${(i / (count - 1)) * 100}%` }}>
                {formatTick(labels[i])}
              </span>
            ))}
          </div>
        </div>
      </div>
    </div>
  )
}
