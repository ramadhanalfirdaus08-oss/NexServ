'use client'

import { useRouter } from 'next/navigation'
import { ChevronDown, FolderPlus, RotateCw, Share2, Upload, Zap } from 'lucide-react'
import { toast } from 'sonner'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { StatusDot } from '@/components/shared/status-badge'
import { useServerStatus } from '@/hooks/use-nexserv'
import { api } from '@/lib/api/client'
import { formatUptime } from '@/lib/format'

export function WelcomeHeader() {
  const router = useRouter()
  const { data: status } = useServerStatus()
  const online = status?.state === 'online'

  async function restart() {
    toast.promise(api.server.restart(), {
      loading: 'Restarting NexServ…',
      success: 'Server restarted',
      error: 'Restart failed',
    })
  }

  return (
    <section className="relative isolate -mx-4 overflow-hidden px-4 pt-4 pb-8 md:-mx-6 md:px-6 lg:-mx-8 lg:-mt-20 lg:px-8 lg:pt-28">
      <div
        aria-hidden="true"
        className="absolute inset-0 -z-10 bg-[url('/images/horizon.png')] bg-cover bg-[position:70%_30%] opacity-70 [mask-image:linear-gradient(to_bottom,black_40%,transparent)]"
      />
      <div className="flex flex-col gap-5 md:flex-row md:items-end md:justify-between">
        <div className="animate-rise">
          <h1 className="text-balance text-3xl font-semibold tracking-tight md:text-4xl">Welcome back, Admin</h1>
          <p className="mt-2 text-pretty text-base leading-relaxed text-muted-foreground">
            {status
              ? online
                ? `Your NexServ server is running smoothly on ${status.deviceModel}.`
                : 'Your NexServ server is currently unreachable.'
              : 'Connecting to your NexServ server…'}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-3 animate-rise [animation-delay:80ms]">
          <div className="glass flex h-12 items-center gap-3 rounded-full px-5" role="status" aria-live="polite">
            <StatusDot status={online ? 'online' : 'offline'} pulse={online} className="size-2.5 [&>span]:size-2.5" />
            <span className={online ? 'font-medium text-success' : 'font-medium text-muted-foreground'}>{online ? 'Online' : 'Offline'}</span>
            <span className="h-4 w-px bg-border" aria-hidden="true" />
            <span className="font-mono text-sm">
              <span className="sr-only">Uptime </span>
              {status ? formatUptime(status.uptimeSeconds) : '—'}
            </span>
          </div>

          <DropdownMenu>
            <DropdownMenuTrigger className="inline-flex h-12 items-center gap-2 rounded-xl bg-primary px-5 text-sm font-medium text-primary-foreground shadow-[0_8px_30px_-8px] shadow-primary/60 transition-colors hover:bg-primary/90">
              <Zap className="size-4 fill-current" aria-hidden="true" />
              Quick Actions
              <ChevronDown className="size-4" aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-52">
              <DropdownMenuItem onClick={() => router.push('/files?upload=1')}>
                <Upload /> Upload files
              </DropdownMenuItem>
              <DropdownMenuItem onClick={() => router.push('/files')}>
                <FolderPlus /> New folder
              </DropdownMenuItem>
              <DropdownMenuItem onClick={() => router.push('/network')}>
                <Share2 /> Share remote link
              </DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem onClick={restart}>
                <RotateCw /> Restart server
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </div>
    </section>
  )
}
