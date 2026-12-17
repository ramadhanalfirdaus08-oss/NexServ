'use client'

import { ArrowDown, ArrowUp, Cable, Copy, Globe, Lock, Router, Signal, Timer, Wifi, ShieldHalf, type LucideIcon } from 'lucide-react'
import { toast } from 'sonner'
import { IconTile } from '@/components/shared/icon-tile'
import { PageHeader } from '@/components/shared/page-header'
import { Panel, PanelHeader } from '@/components/shared/panel'
import { ProgressBar } from '@/components/shared/progress-bar'
import { StatusBadge } from '@/components/shared/status-badge'
import { useLiveMetrics, useNetwork } from '@/hooks/use-nexserv'
import type { NetworkInterface } from '@/lib/api/types'
import { formatBytes, formatDate, formatRate } from '@/lib/format'

const ifaceIcon: Record<NetworkInterface['type'], LucideIcon> = { wifi: Wifi, ethernet: Cable, cellular: Signal, vpn: ShieldHalf }
const methodLabel = { tunnel: 'Secure tunnel', 'port-forward': 'Port forwarding', tailscale: 'Tailscale' }

function copy(text: string) {
  navigator.clipboard?.writeText(text).then(
    () => toast.success('Copied to clipboard'),
    () => toast.error('Could not copy'),
  )
}

export function NetworkOverview() {
  const { data: n } = useNetwork()
  const { data: live } = useLiveMetrics()

  return (
    <div className="flex flex-col gap-5 pt-2">
      <PageHeader title="Network" description="How your server is reachable at home and from anywhere." actions={n && <StatusBadge status={n.status} className="h-8 px-3 text-sm" />} />

      <div className="grid grid-cols-2 gap-4 xl:grid-cols-4">
        <Stat icon={ArrowUp} tone="cyan" label="Upload" value={live ? formatRate(live.uploadBytesPerSec) : '—'} />
        <Stat icon={ArrowDown} tone="primary" label="Download" value={live ? formatRate(live.downloadBytesPerSec) : '—'} />
        <Stat icon={Timer} tone="success" label="Latency" value={n ? `${n.latencyMs} ms` : '—'} />
        <Stat icon={Globe} tone="violet" label="Served this month" value={n ? formatBytes(n.totals.uploadedBytes) : '—'} />
      </div>

      <div className="grid grid-cols-1 gap-5 xl:grid-cols-2">
        <Panel>
          <PanelHeader icon={Globe} tone="violet" title="Remote access" description="Reach NexServ outside your home network" />
          {n ? (
            <div className="flex flex-col gap-4 p-5">
              <div className="flex items-center justify-between gap-3 rounded-lg border border-border bg-background/40 p-3">
                <div className="min-w-0">
                  <p className="text-xs text-muted-foreground">Public URL</p>
                  <p className="truncate font-mono text-sm">{n.remoteAccess.url}</p>
                </div>
                <button type="button" onClick={() => copy(n.remoteAccess.url)} className="rounded-md p-2 text-muted-foreground hover:bg-muted hover:text-foreground" aria-label="Copy public URL">
                  <Copy className="size-4" />
                </button>
              </div>
              <dl className="grid grid-cols-2 gap-4 text-sm">
                <Item label="Status" value={<StatusBadge status={n.remoteAccess.enabled ? 'online' : 'offline'} label={n.remoteAccess.enabled ? 'Enabled' : 'Disabled'} />} />
                <Item label="Method" value={methodLabel[n.remoteAccess.method]} />
                <Item
                  label="TLS"
                  value={
                    <span className="flex items-center gap-1.5">
                      <Lock className="size-3.5 text-success" aria-hidden="true" /> {n.remoteAccess.tlsEnabled ? "Let's Encrypt" : 'Off'}
                    </span>
                  }
                />
                <Item label="Certificate expires" value={formatDate(n.remoteAccess.certificateExpiresAt)} />
              </dl>
            </div>
          ) : (
            <div className="m-5 h-48 animate-pulse rounded-lg bg-muted" />
          )}
        </Panel>

        <Panel>
          <PanelHeader icon={Router} title="Local network" description="Addresses on your LAN" />
          {n ? (
            <dl className="grid grid-cols-2 gap-4 p-5 text-sm">
              <Item label="Local IP" value={<Mono text={n.localIp} />} />
              <Item label="Public IP" value={<Mono text={n.publicIp} />} />
              <Item label="Gateway" value={<Mono text={n.gateway} />} />
              <Item label="DNS" value={<span className="font-mono text-sm">{n.dns.join(', ')}</span>} />
              <Item label="mDNS hostname" value={<Mono text="nexserv.local" />} />
              <Item label="Downloaded" value={formatBytes(n.totals.downloadedBytes)} />
            </dl>
          ) : (
            <div className="m-5 h-48 animate-pulse rounded-lg bg-muted" />
          )}
        </Panel>

        <Panel>
          <PanelHeader title="Interfaces" />
          <ul className="flex flex-col gap-1 p-3">
            {n?.interfaces.map((i) => {
              const Icon = ifaceIcon[i.type]
              return (
                <li key={i.name} className="flex items-center gap-3.5 rounded-lg px-2 py-3">
                  <IconTile icon={Icon} tone={i.active ? 'primary' : 'muted'} size="sm" />
                  <div className="min-w-0 flex-1">
                    <p className="truncate text-sm font-medium">
                      {i.name} {i.ssid && <span className="font-normal text-muted-foreground">· {i.ssid}</span>}
                    </p>
                    <p className="truncate font-mono text-xs text-muted-foreground">
                      {i.ipAddress} · {i.macAddress}
                    </p>
                    {i.signalPercent !== undefined && <ProgressBar value={i.signalPercent} label={`${i.name} signal strength`} className="mt-2 max-w-48" barClassName="bg-cyan" />}
                  </div>
                  <StatusBadge status={i.active ? 'online' : 'offline'} label={i.active ? 'Active' : 'Inactive'} />
                </li>
              )
            })}
          </ul>
        </Panel>

        <Panel>
          <PanelHeader title="Open ports" description="Services exposed by the Axum server" />
          <div className="overflow-x-auto p-5 pt-3">
            <table className="w-full text-sm">
              <thead>
                <tr className="text-left text-xs text-muted-foreground">
                  <th className="py-2 font-medium">Port</th>
                  <th className="py-2 font-medium">Protocol</th>
                  <th className="py-2 font-medium">Service</th>
                </tr>
              </thead>
              <tbody>
                {n?.openPorts.map((p) => (
                  <tr key={`${p.port}-${p.protocol}`} className="border-t border-border/60">
                    <td className="py-2.5 font-mono">{p.port}</td>
                    <td className="py-2.5 text-muted-foreground">{p.protocol}</td>
                    <td className="py-2.5">{p.service}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Panel>
      </div>
    </div>
  )
}

function Mono({ text }: { text: string }) {
  return (
    <button type="button" onClick={() => copy(text)} className="font-mono text-sm hover:text-primary" title="Copy">
      {text}
    </button>
  )
}

function Item({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <div className="min-w-0">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="mt-1 truncate">{value}</dd>
    </div>
  )
}

function Stat({ icon, tone, label, value }: { icon: LucideIcon; tone: 'cyan' | 'primary' | 'success' | 'violet'; label: string; value: string }) {
  return (
    <div className="glass flex items-center gap-3.5 rounded-xl p-4 md:p-5">
      <IconTile icon={icon} tone={tone} />
      <div className="min-w-0">
        <p className="truncate text-xs text-muted-foreground md:text-sm">{label}</p>
        <p className="truncate text-lg font-semibold tabular-nums md:text-xl">{value}</p>
      </div>
    </div>
  )
}
