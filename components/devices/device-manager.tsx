'use client'

import { useState } from 'react'
import { KeyRound, MonitorSmartphone, RefreshCw, ShieldCheck, Trash2, Wifi } from 'lucide-react'
import { toast } from 'sonner'
import { Switch } from '@/components/ui/switch'
import { IconTile } from '@/components/shared/icon-tile'
import { PageHeader } from '@/components/shared/page-header'
import { Panel, PanelHeader } from '@/components/shared/panel'
import { StatusBadge } from '@/components/shared/status-badge'
import { useDevices } from '@/hooks/use-nexserv'
import { api } from '@/lib/api/client'
import type { Device } from '@/lib/api/types'
import { formatBytes, formatRelative } from '@/lib/format'
import { DeviceIcon } from './device-icon'

function pairingCode() {
  return Array.from({ length: 6 }, () => Math.floor(Math.random() * 10)).join('')
}

export function DeviceManager() {
  const { data: devices, mutate } = useDevices()
  const [code, setCode] = useState('482 913')

  const online = devices?.filter((d) => d.status === 'online').length ?? 0
  const trusted = devices?.filter((d) => d.trusted).length ?? 0
  const transferred = devices?.reduce((s, d) => s + d.transferredBytes, 0) ?? 0

  async function setTrusted(d: Device, value: boolean) {
    await mutate((prev = []) => prev.map((x) => (x.id === d.id ? { ...x, trusted: value } : x)), { revalidate: false })
    await api.devices.setTrusted(d.id, value)
    toast.success(value ? `${d.name} is now trusted` : `${d.name} will require approval`)
  }

  async function revoke(d: Device) {
    await api.devices.revoke(d.id)
    await mutate((prev = []) => prev.filter((x) => x.id !== d.id), { revalidate: false })
    toast.success(`Revoked access for ${d.name}`)
  }

  return (
    <div className="flex flex-col gap-5 pt-2">
      <PageHeader title="Devices" description="Clients that can reach this server, and what they are allowed to do." />

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
        <Stat icon={Wifi} tone="success" label="Online now" value={`${online} / ${devices?.length ?? 0}`} />
        <Stat icon={ShieldCheck} tone="primary" label="Trusted devices" value={String(trusted)} />
        <Stat icon={MonitorSmartphone} tone="violet" label="Transferred this month" value={formatBytes(transferred)} />
      </div>

      <div className="grid grid-cols-1 gap-5 xl:grid-cols-[minmax(0,1fr)_340px]">
        <Panel>
          <PanelHeader title="All devices" description="Trusted devices skip approval prompts" />
          <ul className="flex flex-col p-3">
            {devices
              ? devices.map((d) => (
                  <li key={d.id} className="flex flex-col gap-3 rounded-lg px-2 py-3.5 transition-colors hover:bg-muted/50 sm:flex-row sm:items-center sm:gap-4">
                    <div className="flex min-w-0 flex-1 items-center gap-3.5">
                      <span className="flex size-11 shrink-0 items-center justify-center rounded-full bg-muted ring-1 ring-border">
                        <DeviceIcon type={d.type} className="size-5 text-muted-foreground" />
                      </span>
                      <div className="min-w-0">
                        <p className="flex items-center gap-2 truncate text-sm font-medium">
                          {d.name}
                          {d.isHost && <span className="rounded bg-primary/15 px-1.5 py-0.5 text-[10px] font-semibold tracking-wide text-primary uppercase">Host</span>}
                        </p>
                        <p className="truncate text-xs text-muted-foreground">
                          {d.os} · <span className="font-mono">{d.ipAddress}</span> · {d.status === 'online' ? 'Active now' : `Seen ${formatRelative(d.lastSeen)}`}
                        </p>
                      </div>
                    </div>
                    <div className="flex items-center gap-4 pl-14 sm:pl-0">
                      <span className="hidden w-20 text-right font-mono text-xs text-muted-foreground lg:block">{formatBytes(d.transferredBytes)}</span>
                      <StatusBadge status={d.status} />
                      <label className="flex items-center gap-2 text-xs text-muted-foreground">
                        <Switch checked={d.trusted} disabled={d.isHost} onCheckedChange={(v) => setTrusted(d, v)} aria-label={`Trust ${d.name}`} />
                        <span className="hidden sm:inline">Trusted</span>
                      </label>
                      <button
                        type="button"
                        disabled={d.isHost}
                        onClick={() => revoke(d)}
                        className="rounded-md p-2 text-muted-foreground transition-colors hover:bg-destructive/10 hover:text-destructive disabled:pointer-events-none disabled:opacity-30"
                        aria-label={`Revoke ${d.name}`}
                      >
                        <Trash2 className="size-4" />
                      </button>
                    </div>
                  </li>
                ))
              : Array.from({ length: 4 }, (_, i) => <li key={i} className="m-1 h-16 animate-pulse rounded-lg bg-muted" />)}
          </ul>
        </Panel>

        <Panel>
          <PanelHeader icon={KeyRound} title="Pair a new device" description="Open the NexServ app or web client" />
          <div className="flex flex-col gap-5 p-5">
            <div className="rounded-lg border border-border bg-background/40 p-5 text-center">
              <p className="text-xs text-muted-foreground">Pairing code</p>
              <p className="mt-2 font-mono text-3xl font-semibold tracking-[0.2em] text-primary" aria-live="polite">
                {code}
              </p>
              <p className="mt-2 text-xs text-muted-foreground">Expires in 5 minutes</p>
            </div>
            <ol className="flex list-decimal flex-col gap-2 pl-4 text-sm leading-relaxed text-muted-foreground marker:text-foreground/60">
              <li>Join the same Wi-Fi network as the server.</li>
              <li>
                Visit <span className="font-mono text-foreground">nexserv.local:8443</span>
              </li>
              <li>Enter the code above to request access.</li>
            </ol>
            <button
              type="button"
              onClick={() => {
                const c = pairingCode()
                setCode(`${c.slice(0, 3)} ${c.slice(3)}`)
                toast('New pairing code generated')
              }}
              className="inline-flex h-10 items-center justify-center gap-2 rounded-lg border border-border bg-muted/40 text-sm font-medium transition-colors hover:bg-muted"
            >
              <RefreshCw className="size-4" aria-hidden="true" /> Regenerate code
            </button>
          </div>
        </Panel>
      </div>
    </div>
  )
}

function Stat({ icon, tone, label, value }: { icon: typeof Wifi; tone: 'success' | 'primary' | 'violet'; label: string; value: string }) {
  return (
    <div className="glass flex items-center gap-4 rounded-xl p-5">
      <IconTile icon={icon} tone={tone} />
      <div>
        <p className="text-sm text-muted-foreground">{label}</p>
        <p className="text-xl font-semibold tabular-nums">{value}</p>
      </div>
    </div>
  )
}
