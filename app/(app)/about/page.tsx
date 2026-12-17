import type { Metadata } from 'next'
import { BookOpen, Bug, Code2, GitFork, Scale } from 'lucide-react'
import { LogoMark } from '@/components/shared/logo'
import { PageHeader } from '@/components/shared/page-header'
import { Panel, PanelHeader } from '@/components/shared/panel'

export const metadata: Metadata = { title: 'About' }

const stack = [
  { name: 'Rust', version: '1.83', role: 'Language' },
  { name: 'Axum', version: '0.8', role: 'HTTP framework' },
  { name: 'Tokio', version: '1.42', role: 'Async runtime' },
  { name: 'Tower HTTP', version: '0.6', role: 'Middleware' },
  { name: 'SQLx + SQLite', version: '0.8', role: 'Metadata index' },
  { name: 'rustls', version: '0.23', role: 'TLS' },
]

const endpoints = ['GET /api/v1/server/status', 'GET /api/v1/metrics/live', 'GET /api/v1/files?path=', 'POST /api/v1/photos', 'PATCH /api/v1/settings']

const links = [
  { href: 'https://github.com/ramadhanalfirdaus08-oss/NexServ', label: 'Source code', icon: GitFork },
  { href: 'https://github.com/ramadhanalfirdaus08-oss/NexServ/wiki/_new', label: 'Documentation', icon: BookOpen },
  { href: 'https://github.com/ramadhanalfirdaus08-oss/NexServ/issues', label: 'Report an issue', icon: Bug },
]

export default function AboutPage() {
  return (
    <div className="flex flex-col gap-5 pt-2">
      <PageHeader title="About" description="The open-source personal cloud that runs on your Android phone." />

      <Panel className="flex-row flex-wrap items-center gap-6 p-6">
        <LogoMark className="size-16" />
        <div className="min-w-0 flex-1">
          <p className="text-2xl font-semibold tracking-tight">NexServ</p>
          <p className="text-muted-foreground">Your Android. Your Server.</p>
        </div>
        <dl className="grid grid-cols-3 gap-6 text-sm">
          <div>
            <dt className="text-xs text-muted-foreground">Version</dt>
            <dd className="mt-1 font-mono">1.0.0</dd>
          </div>
          <div>
            <dt className="text-xs text-muted-foreground">Channel</dt>
            <dd className="mt-1">Stable</dd>
          </div>
          <div>
            <dt className="text-xs text-muted-foreground">License</dt>
            <dd className="mt-1">AGPL-3.0</dd>
          </div>
        </dl>
      </Panel>

      <div className="grid grid-cols-1 gap-5 xl:grid-cols-2">
        <Panel>
          <PanelHeader icon={Code2} tone="warning" title="Rust backend" description="Native binary compiled for aarch64-linux-android" />
          <ul className="flex flex-col p-3">
            {stack.map((s) => (
              <li key={s.name} className="flex items-center justify-between gap-4 rounded-lg px-2 py-2.5 text-sm">
                <span className="font-medium">{s.name}</span>
                <span className="flex items-center gap-4 text-muted-foreground">
                  <span className="hidden sm:inline">{s.role}</span>
                  <span className="w-12 text-right font-mono text-xs">{s.version}</span>
                </span>
              </li>
            ))}
          </ul>
        </Panel>

        <Panel>
          <PanelHeader title="REST API" description="This dashboard talks to the Axum server over /api/v1" />
          <div className="flex flex-col gap-4 p-5">
            <ul className="flex flex-col gap-1.5 rounded-lg border border-border bg-background/60 p-3 font-mono text-xs">
              {endpoints.map((e) => (
                <li key={e} className="text-muted-foreground">
                  <span className="text-primary">{e.split(' ')[0]}</span> {e.split(' ')[1]}
                </li>
              ))}
            </ul>
            <p className="text-sm leading-relaxed text-muted-foreground">
              Set <code className="rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground">NEXT_PUBLIC_NEXSERV_API_URL</code> to point the dashboard at a running
              server. Without it, the UI uses bundled sample data.
            </p>
          </div>
        </Panel>

        <Panel className="xl:col-span-2">
          <PanelHeader icon={Scale} tone="success" title="Open source" description="Built in the open by the NexServ community" />
          <div className="flex flex-col gap-5 p-5 md:flex-row md:items-center md:justify-between">
            <p className="max-w-2xl text-sm leading-relaxed text-muted-foreground">
              NexServ is free software. Your files never leave hardware you own, there is no telemetry, and every line of the server and this dashboard is available to
              audit, fork and improve.
            </p>
            <div className="flex flex-wrap gap-2">
              {links.map((l) => (
                <a
                  key={l.href}
                  href={l.href}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex h-10 items-center gap-2 rounded-lg border border-border bg-muted/40 px-4 text-sm font-medium transition-colors hover:bg-muted"
                >
                  <l.icon className="size-4" aria-hidden="true" /> {l.label}
                </a>
              ))}
            </div>
          </div>
        </Panel>
      </div>
    </div>
  )
}
