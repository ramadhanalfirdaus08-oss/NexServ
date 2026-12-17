import { useId } from 'react'
import { smoothPath, toPoints } from '@/lib/chart'
import { toneVar, type Tone } from './tone'

interface SparklineProps {
  values: number[]
  tone?: Tone
  min?: number
  max?: number
  className?: string
}

const W = 240
const H = 56

export function Sparkline({ values, tone = 'primary', min, max, className }: SparklineProps) {
  const id = useId()
  if (values.length < 2) return <div className={className} />
  const lo = min ?? Math.min(...values) * 0.9
  const hi = max ?? Math.max(...values) * 1.08
  const line = smoothPath(toPoints(values, W, H, lo, hi, 4))
  const area = `${line} L${W},${H} L0,${H} Z`
  const color = toneVar[tone]

  return (
    <svg viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none" className={className} aria-hidden="true">
      <defs>
        <linearGradient id={`${id}-fill`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor={color} stopOpacity="0.28" />
          <stop offset="100%" stopColor={color} stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d={area} fill={`url(#${id}-fill)`} />
      <path d={line} fill="none" stroke={color} strokeWidth="1.75" vectorEffect="non-scaling-stroke" strokeLinecap="round" />
    </svg>
  )
}
