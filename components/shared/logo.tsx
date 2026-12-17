import { useId } from 'react'
import { cn } from '@/lib/utils'

export function LogoMark({ className }: { className?: string }) {
  const id = useId()
  return (
    <svg viewBox="0 0 48 48" className={cn('shrink-0', className)} aria-hidden="true">
      <defs>
        <linearGradient id={`${id}-n`} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stopColor="var(--cyan)" />
          <stop offset="55%" stopColor="var(--primary)" />
          <stop offset="100%" stopColor="var(--violet)" />
        </linearGradient>
      </defs>
      <path
        d="M10 38 L14 10 L34 38 L38 10"
        fill="none"
        stroke={`url(#${id}-n)`}
        strokeWidth="5.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path d="M10 38 L14 10 L34 38 L38 10" fill="none" stroke="var(--foreground)" strokeOpacity="0.25" strokeWidth="1" strokeLinejoin="round" />
    </svg>
  )
}
