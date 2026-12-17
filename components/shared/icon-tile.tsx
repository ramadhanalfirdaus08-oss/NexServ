import type { LucideIcon } from 'lucide-react'
import { cn } from '@/lib/utils'
import { toneTile, type Tone } from './tone'

interface IconTileProps {
  icon: LucideIcon
  tone?: Tone
  size?: 'sm' | 'md' | 'lg'
  className?: string
}

const sizes = {
  sm: 'size-8 [&_svg]:size-4',
  md: 'size-10 [&_svg]:size-5',
  lg: 'size-12 [&_svg]:size-6',
}

export function IconTile({ icon: Icon, tone = 'primary', size = 'md', className }: IconTileProps) {
  return (
    <span
      className={cn('inline-flex shrink-0 items-center justify-center rounded-lg ring-1 ring-inset', sizes[size], toneTile[tone], className)}
    >
      <Icon aria-hidden="true" />
    </span>
  )
}
