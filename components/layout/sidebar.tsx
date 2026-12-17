'use client'

import Link from 'next/link'
import { usePathname } from 'next/navigation'
import { GitFork, PanelLeftClose, PanelLeftOpen, X } from 'lucide-react'
import { useServerStatus } from '@/hooks/use-nexserv'
import { formatUptime } from '@/lib/format'
import { cn } from '@/lib/utils'
import { LogoMark } from '@/components/shared/logo'
import { StatusDot } from '@/components/shared/status-badge'
import { isActive, navItems } from './nav-items'

interface SidebarProps {
  collapsed: boolean
  onToggleCollapsed: () => void
  mobileOpen: boolean
  onCloseMobile: () => void
}

export function Sidebar({ collapsed, onToggleCollapsed, mobileOpen, onCloseMobile }: SidebarProps) {
  const pathname = usePathname()
  const { data: status } = useServerStatus()
  const online = status?.state === 'online'
  // On mobile the drawer always shows labels.
  const compact = collapsed && !mobileOpen

  return (
    <>
      <div
        className={cn(
          'fixed inset-0 z-40 bg-background/70 backdrop-blur-sm transition-opacity lg:hidden',
          mobileOpen ? 'opacity-100' : 'pointer-events-none opacity-0',
        )}
        onClick={onCloseMobile}
        aria-hidden="true"
      />

      <aside
        id="app-sidebar"
        aria-label="Primary"
        className={cn(
          'fixed inset-y-0 left-0 z-50 flex flex-col border-r border-sidebar-border bg-sidebar backdrop-blur-xl transition-[width,transform] duration-300',
          'w-72 lg:translate-x-0',
          mobileOpen ? 'translate-x-0' : '-translate-x-full',
          collapsed ? 'lg:w-[76px]' : 'lg:w-64',
        )}
      >
        <div className={cn('flex items-start justify-between px-5 pt-6 pb-8', compact && 'lg:justify-center lg:px-0')}>
          <Link href="/" className="flex min-w-0 items-center gap-3 rounded-lg" onClick={onCloseMobile}>
            <LogoMark className="size-10" />
            <div className={cn('min-w-0', compact && 'lg:hidden')}>
              <p className="text-xl font-semibold leading-none tracking-tight">NexServ</p>
              <p className="mt-1.5 truncate text-xs text-muted-foreground">Your Android. Your Server.</p>
            </div>
          </Link>
          <button
            type="button"
            onClick={onCloseMobile}
            className="rounded-md p-1.5 text-muted-foreground hover:bg-muted hover:text-foreground lg:hidden"
            aria-label="Close navigation"
          >
            <X className="size-5" />
          </button>
        </div>

        <nav className="scrollbar-thin flex-1 overflow-y-auto px-3">
          <ul className="flex flex-col gap-1">
            {navItems.map((item) => {
              const active = isActive(pathname, item.href)
              const Icon = item.icon
              return (
                <li key={item.href}>
                  <Link
                    href={item.href}
                    onClick={onCloseMobile}
                    aria-current={active ? 'page' : undefined}
                    title={compact ? item.label : undefined}
                    className={cn(
                      'group relative flex h-11 items-center gap-3 rounded-lg px-3 text-sm font-medium transition-colors',
                      compact && 'lg:justify-center lg:px-0',
                      active
                        ? 'bg-primary/18 text-sidebar-accent-foreground ring-1 ring-inset ring-primary/35'
                        : 'text-sidebar-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground',
                    )}
                  >
                    {active && <span className="absolute inset-y-2 left-0 w-0.5 rounded-full bg-primary" aria-hidden="true" />}
                    <Icon className={cn('size-5 shrink-0', active ? 'text-primary' : 'text-muted-foreground group-hover:text-foreground')} aria-hidden="true" />
                    <span className={cn(compact && 'lg:sr-only')}>{item.label}</span>
                  </Link>
                </li>
              )
            })}
          </ul>
        </nav>

        <div className="flex flex-col gap-2 p-3">
          <a
            href="https://github.com/nexserv/nexserv"
            target="_blank"
            rel="noreferrer"
            title={compact ? 'NexServ on GitHub' : undefined}
            className={cn(
              'flex items-center gap-3 rounded-lg border border-border bg-muted/50 px-3 py-2.5 transition-colors hover:bg-muted',
              compact && 'lg:justify-center lg:px-0',
            )}
          >
            <GitFork className="size-5 shrink-0 text-muted-foreground" aria-hidden="true" />
            <div className={cn('min-w-0 leading-tight', compact && 'lg:sr-only')}>
              <p className="text-xs font-medium">
                NexServ <span className="font-mono text-muted-foreground">v{status?.version ?? '1.0.0'}</span>
              </p>
              <p className="text-[11px] text-muted-foreground">Open Source Project</p>
            </div>
          </a>

          <div
            className={cn('flex items-center gap-3 rounded-lg border border-border bg-muted/50 px-3 py-2.5', compact && 'lg:justify-center lg:px-0')}
            role="status"
            title={compact ? (online ? 'Server online' : 'Server offline') : undefined}
          >
            <StatusDot status={online ? 'online' : 'offline'} pulse={online} />
            <div className={cn('min-w-0 leading-tight', compact && 'lg:sr-only')}>
              <p className="text-xs font-medium">{online ? 'Server Online' : status ? 'Server Offline' : 'Connecting…'}</p>
              <p className="font-mono text-[11px] text-muted-foreground">Uptime: {status ? formatUptime(status.uptimeSeconds) : '—'}</p>
            </div>
          </div>

          <button
            type="button"
            onClick={onToggleCollapsed}
            aria-controls="app-sidebar"
            aria-expanded={!collapsed}
            className={cn(
              'hidden h-9 items-center gap-3 rounded-lg px-3 text-xs text-muted-foreground transition-colors hover:bg-muted hover:text-foreground lg:flex',
              compact && 'justify-center px-0',
            )}
          >
            {collapsed ? <PanelLeftOpen className="size-4" aria-hidden="true" /> : <PanelLeftClose className="size-4" aria-hidden="true" />}
            <span className={cn(compact && 'sr-only')}>{collapsed ? 'Expand sidebar' : 'Collapse sidebar'}</span>
          </button>
        </div>
      </aside>
    </>
  )
}
