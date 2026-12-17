import { Laptop, Monitor, Smartphone, Tablet, Tv } from 'lucide-react'
import type { DeviceType } from '@/lib/api/types'

const icons = { phone: Smartphone, laptop: Laptop, desktop: Monitor, tablet: Tablet, tv: Tv }

export function DeviceIcon({ type, className }: { type: DeviceType; className?: string }) {
  const Icon = icons[type]
  return <Icon className={className} aria-hidden="true" />
}
