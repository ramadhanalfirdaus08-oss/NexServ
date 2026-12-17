'use client'

import { useState } from 'react'
import { HardDrive, Server, ShieldCheck, Terminal } from 'lucide-react'
import { toast } from 'sonner'
import { Switch } from '@/components/ui/switch'
import { PageHeader } from '@/components/shared/page-header'
import { Panel, PanelHeader } from '@/components/shared/panel'
import { useSettings } from '@/hooks/use-nexserv'
import { api } from '@/lib/api/client'
import type { ServerSettings } from '@/lib/api/types'

const inputClass =
  'h-10 w-full rounded-lg border border-border bg-background/40 px-3 text-sm outline-none transition-colors focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/30'

export function SettingsForm() {
  const { data: saved, mutate } = useSettings()
  const [draft, setDraft] = useState<Partial<ServerSettings>>({})
  const [saving, setSaving] = useState(false)

  if (!saved) {
    return (
      <div className="flex flex-col gap-5 pt-2">
        <PageHeader title="Settings" />
        {Array.from({ length: 3 }, (_, i) => (
          <div key={i} className="glass h-56 animate-pulse rounded-xl" />
        ))}
      </div>
    )
  }

  const s: ServerSettings = { ...saved, ...draft }
  const dirty = Object.keys(draft).length > 0
  const set = <K extends keyof ServerSettings>(key: K, value: ServerSettings[K]) => setDraft((d) => ({ ...d, [key]: value }))

  async function save(e: React.FormEvent) {
    e.preventDefault()
    if (!Number.isInteger(s.port) || s.port < 1024 || s.port > 65535) {
      toast.error('Port must be between 1024 and 65535')
      return
    }
    if (!s.serverName.trim()) {
      toast.error('Server name is required')
      return
    }
    setSaving(true)
    try {
      const next = await api.settings.update(draft)
      await mutate(next, { revalidate: false })
      setDraft({})
      toast.success('Settings saved', { description: draft.port ? 'Restart the server to apply the new port.' : undefined })
    } finally {
      setSaving(false)
    }
  }

  return (
    <form onSubmit={save} className="flex flex-col gap-5 pt-2">
      <PageHeader
        title="Settings"
        description="Configure how NexServ runs on this device."
        actions={
          <>
            <button type="button" disabled={!dirty} onClick={() => setDraft({})} className="h-10 rounded-lg px-4 text-sm text-muted-foreground transition-colors hover:text-foreground disabled:opacity-40">
              Discard
            </button>
            <button type="submit" disabled={!dirty || saving} className="h-10 rounded-lg bg-primary px-5 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90 disabled:opacity-50">
              {saving ? 'Saving…' : 'Save changes'}
            </button>
          </>
        }
      />

      <div className="grid grid-cols-1 gap-5 xl:grid-cols-2">
        <Panel>
          <PanelHeader icon={Server} title="Server" description="Identity and runtime" />
          <div className="flex flex-col gap-4 p-5">
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-[1fr_140px]">
              <Field label="Server name" htmlFor="serverName">
                <input id="serverName" maxLength={48} value={s.serverName} onChange={(e) => set('serverName', e.target.value)} className={inputClass} />
              </Field>
              <Field label="Port" htmlFor="port">
                <input id="port" type="number" min={1024} max={65535} value={s.port} onChange={(e) => set('port', Number(e.target.value))} className={`${inputClass} font-mono`} />
              </Field>
            </div>
            <Toggle label="Start on boot" hint="Launch NexServ when the phone restarts" checked={s.autoStartOnBoot} onChange={(v) => set('autoStartOnBoot', v)} />
            <Toggle label="Keep device awake" hint="Hold a wake lock while clients are connected" checked={s.keepAwake} onChange={(v) => set('keepAwake', v)} />
            <Toggle label="Wi-Fi only" hint="Pause remote access on mobile data" checked={s.wifiOnly} onChange={(v) => set('wifiOnly', v)} />
          </div>
        </Panel>

        <Panel id="security">
          <PanelHeader icon={ShieldCheck} tone="success" title="Security" description="Authentication and transport" />
          <div className="flex flex-col gap-4 p-5">
            <Toggle label="Require sign-in" hint="Every request needs a valid session token" checked={s.requireAuth} onChange={(v) => set('requireAuth', v)} />
            <Toggle label="Two-factor authentication" hint="TOTP codes for the admin account" checked={s.twoFactor} onChange={(v) => set('twoFactor', v)} />
            <Toggle label="HTTPS only" hint="Redirect plain HTTP to TLS" checked={s.httpsOnly} onChange={(v) => set('httpsOnly', v)} />
            <Toggle label="Allow new devices" hint="Accept new pairing requests" checked={s.allowNewDevices} onChange={(v) => set('allowNewDevices', v)} />
            <Field label="Session timeout" htmlFor="timeout">
              <select id="timeout" value={s.sessionTimeoutMinutes} onChange={(e) => set('sessionTimeoutMinutes', Number(e.target.value))} className={inputClass}>
                {[15, 30, 60, 240, 1440].map((m) => (
                  <option key={m} value={m}>
                    {m < 60 ? `${m} minutes` : m === 1440 ? '24 hours' : `${m / 60} hours`}
                  </option>
                ))}
              </select>
            </Field>
          </div>
        </Panel>

        <Panel>
          <PanelHeader icon={HardDrive} tone="violet" title="Storage & media" />
          <div className="flex flex-col gap-4 p-5">
            <Field label="Storage root" htmlFor="root">
              <input id="root" value={s.storageRoot} onChange={(e) => set('storageRoot', e.target.value)} className={`${inputClass} font-mono`} />
            </Field>
            <Toggle label="Auto-backup photos" hint="Index new camera photos automatically" checked={s.autoBackupPhotos} onChange={(v) => set('autoBackupPhotos', v)} />
            <Field label="Thumbnail quality" htmlFor="thumb">
              <select id="thumb" value={s.thumbnailQuality} onChange={(e) => set('thumbnailQuality', e.target.value as ServerSettings['thumbnailQuality'])} className={inputClass}>
                <option value="low">Low · faster</option>
                <option value="medium">Medium</option>
                <option value="high">High · sharper</option>
              </select>
            </Field>
          </div>
        </Panel>

        <Panel>
          <PanelHeader icon={Terminal} tone="cyan" title="Diagnostics" />
          <div className="flex flex-col gap-4 p-5">
            <Field label="Log level" htmlFor="log">
              <select id="log" value={s.logLevel} onChange={(e) => set('logLevel', e.target.value as ServerSettings['logLevel'])} className={`${inputClass} font-mono`}>
                {(['error', 'warn', 'info', 'debug', 'trace'] as const).map((l) => (
                  <option key={l} value={l}>
                    {l}
                  </option>
                ))}
              </select>
            </Field>
            <pre className="scrollbar-thin overflow-x-auto rounded-lg border border-border bg-background/60 p-3 font-mono text-xs leading-relaxed text-muted-foreground">
              {`RUST_LOG=nexserv=${s.logLevel},tower_http=info\nNEXSERV_PORT=${s.port}\nNEXSERV_ROOT=${s.storageRoot}`}
            </pre>
          </div>
        </Panel>
      </div>
    </form>
  )
}

function Field({ label, htmlFor, children }: { label: string; htmlFor: string; children: React.ReactNode }) {
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={htmlFor} className="text-sm font-medium">
        {label}
      </label>
      {children}
    </div>
  )
}

function Toggle({ label, hint, checked, onChange }: { label: string; hint: string; checked: boolean; onChange: (v: boolean) => void }) {
  return (
    <label className="flex cursor-pointer items-center justify-between gap-4">
      <span>
        <span className="block text-sm font-medium">{label}</span>
        <span className="block text-xs leading-relaxed text-muted-foreground">{hint}</span>
      </span>
      <Switch checked={checked} onCheckedChange={onChange} />
    </label>
  )
}
