'use client'

import Link from 'next/link'
import { Bell, ChevronDown, Info, LogOut, Menu, Moon, Search, Settings, ShieldCheck, TriangleAlert, CircleCheck } from 'lucide-react'
import { toast } from 'sonner'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { useNotifications } from '@/hooks/use-nexserv'
import { formatRelative } from '@/lib/format'
import { cn } from '@/lib/utils'

const levelIcon = { info: Info, success: CircleCheck, warning: TriangleAlert }
const levelColor = { info: 'text-primary', success: 'text-success', warning: 'text-warning' }

export function Topbar({ onOpenMobile, onOpenSearch }: { onOpenMobile: () => void; onOpenSearch: () => void }) {
  const { data: notifications } = useNotifications()
  const unread = notifications?.filter((n) => !n.read).length ?? 0

  return (
    <header className="sticky top-0 z-30 border-b border-border/60 bg-background/60 backdrop-blur-xl lg:border-transparent lg:bg-transparent lg:backdrop-blur-none">
      <div className="mx-auto flex h-16 max-w-[1600px] items-center gap-3 px-4 md:px-6 lg:h-20 lg:px-8">
        <button
          type="button"
          onClick={onOpenMobile}
          aria-controls="app-sidebar"
          className="rounded-md p-2 text-muted-foreground hover:bg-muted hover:text-foreground lg:hidden"
          aria-label="Open navigation"
        >
          <Menu className="size-5" />
        </button>

        <button
          type="button"
          onClick={onOpenSearch}
          className="glass flex h-11 w-full max-w-lg items-center gap-3 rounded-full px-4 text-left text-sm text-muted-foreground transition-colors hover:text-foreground"
        >
          <Search className="size-4 shrink-0" aria-hidden="true" />
          <span className="flex-1 truncate">Search anything…</span>
          <kbd className="hidden rounded border border-border px-1.5 py-0.5 font-mono text-[10px] sm:inline">Ctrl K</kbd>
        </button>

        <div className="ml-auto flex items-center gap-1 sm:gap-2">
          <DropdownMenu>
            <DropdownMenuTrigger
              className="relative rounded-full p-2.5 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
              aria-label={`Notifications${unread ? `, ${unread} unread` : ''}`}
            >
              <Bell className="size-5" />
              {unread > 0 && <span className="absolute top-2 right-2 size-2 rounded-full bg-violet ring-2 ring-background" aria-hidden="true" />}
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-80">
              <DropdownMenuGroup>
                <DropdownMenuLabel>Notifications</DropdownMenuLabel>
              </DropdownMenuGroup>
              <DropdownMenuSeparator />
              {notifications?.map((n) => {
                const Icon = levelIcon[n.level]
                return (
                  <DropdownMenuItem key={n.id} className="items-start gap-3 py-2.5">
                    <Icon className={cn('mt-0.5 size-4', levelColor[n.level])} />
                    <div className="min-w-0 flex-1">
                      <p className={cn('text-sm', !n.read && 'font-medium')}>{n.title}</p>
                      <p className="text-xs leading-relaxed text-muted-foreground">{n.body}</p>
                      <p className="mt-1 text-[11px] text-muted-foreground">{formatRelative(n.createdAt)}</p>
                    </div>
                  </DropdownMenuItem>
                )
              })}
            </DropdownMenuContent>
          </DropdownMenu>

          <button
            type="button"
            onClick={() => toast('Dark mode is the only theme for now', { description: 'A light theme is on the NexServ roadmap.' })}
            className="hidden rounded-full p-2.5 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground sm:inline-flex"
            aria-label="Theme"
          >
            <Moon className="size-5" />
          </button>

          <DropdownMenu>
            <DropdownMenuTrigger className="flex items-center gap-2 rounded-full p-1 pr-2 transition-colors hover:bg-muted" aria-label="Account menu">
              <span className="flex size-9 items-center justify-center rounded-full bg-violet/80 text-sm font-semibold text-primary-foreground ring-2 ring-violet/30">
                A
              </span>
              <ChevronDown className="size-4 text-muted-foreground" aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-56">
              <DropdownMenuGroup>
                <DropdownMenuLabel>
                  <p className="text-sm font-medium text-foreground">Admin</p>
                  <p className="text-xs font-normal">admin@nexserv.local</p>
                </DropdownMenuLabel>
              </DropdownMenuGroup>
              <DropdownMenuSeparator />
              <DropdownMenuItem render={<Link href="/settings" />}>
                <Settings /> Server settings
              </DropdownMenuItem>
              <DropdownMenuItem render={<Link href="/settings#security" />}>
                <ShieldCheck /> Security
              </DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem variant="destructive" onClick={() => toast.success('Signed out of this session')}>
                <LogOut /> Sign out
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </div>
    </header>
  )
}
