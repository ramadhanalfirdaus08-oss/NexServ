import { toneVar, type Tone } from './tone'

export interface DonutSegment {
  id: string
  value: number
  tone: Tone
}

interface DonutProps {
  segments: DonutSegment[]
  total: number
  size?: number
  thickness?: number
  children?: React.ReactNode
  label: string
}

export function Donut({ segments, total, size = 168, thickness = 14, children, label }: DonutProps) {
  const r = (size - thickness) / 2
  const c = 2 * Math.PI * r
  const gap = segments.length > 1 ? 3 : 0
  let offset = 0

  return (
    <div className="relative shrink-0" style={{ width: size, height: size }} role="img" aria-label={label}>
      <svg viewBox={`0 0 ${size} ${size}`} className="size-full -rotate-90">
        <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--foreground)" strokeOpacity="0.06" strokeWidth={thickness} />
        {segments.map((seg) => {
          const len = (seg.value / total) * c
          const dash = Math.max(0, len - gap)
          const el = (
            <circle
              key={seg.id}
              cx={size / 2}
              cy={size / 2}
              r={r}
              fill="none"
              stroke={toneVar[seg.tone]}
              strokeWidth={thickness}
              strokeDasharray={`${dash} ${c - dash}`}
              strokeDashoffset={-offset}
              className="transition-[stroke-dasharray] duration-700"
            />
          )
          offset += len
          return el
        })}
      </svg>
      <div className="absolute inset-0 flex flex-col items-center justify-center text-center">{children}</div>
    </div>
  )
}
