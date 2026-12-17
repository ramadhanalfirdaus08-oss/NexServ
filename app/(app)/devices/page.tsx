import type { Metadata } from 'next'
import { DeviceManager } from '@/components/devices/device-manager'

export const metadata: Metadata = { title: 'Devices' }

export default function DevicesPage() {
  return <DeviceManager />
}
