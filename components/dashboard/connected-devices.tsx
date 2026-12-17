'use client'

import { MonitorSmartphone } from 'lucide-react'
import { DeviceIcon } from '@/components/devices/device-icon'
import { Panel, PanelHeader } from '@/components/shared/panel'
import { StatusBadge } from '@/components/shared/status-badge'
import { useDevices } from '@/hooks/use-nexserv'

export function ConnectedDevices() {
  const { data: devices } = useDevices()
  const list = devices?.filter((d) => d.status !== 'offline').slice(0, 3)

  return (
    <Panel>
      <PanelHeader icon={MonitorSmartphone} tone="warning" title="Connected Devices" href="/devices" />
      <ul className="flex flex-1 flex-col gap-1 p-3">
        {list
          ? list.map((d) => (
              <li key={d.id} className="flex items-center gap-3.5 rounded-lg px-2 py-2.5 transition-colors hover:bg-muted">
                <span className="flex size-10 shrink-0 items-center justify-center rounded-full bg-muted ring-1 ring-border">
                  <DeviceIcon type={d.type} className="size-5 text-muted-foreground" />
                </span>
                <div className="min-w-0 flex-1">
                  <p className="truncate text-sm font-medium">{d.name}</p>
                  <p className="truncate text-xs text-muted-foreground">
                    {d.os} <span aria-hidden="true">·</span> <span className="font-mono">{d.ipAddress}</span>
                  </p>
                </div>
                <StatusBadge status={d.status} />
              </li>
            ))
          : Array.from({ length: 3 }, (_, i) => <li key={i} className="h-14 animate-pulse rounded-lg bg-muted" />)}
      </ul>
    </Panel>
  )
}
