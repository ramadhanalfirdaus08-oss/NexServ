import Link from 'next/link'
import { CloudUpload, FolderOpen, Image, Settings, Zap, type LucideIcon } from 'lucide-react'
import { Panel, PanelHeader } from '@/components/shared/panel'
import { toneText, type Tone } from '@/components/shared/tone'
import { cn } from '@/lib/utils'

const shortcuts: { href: string; label: string; icon: LucideIcon; tone: Tone }[] = [
  { href: '/files?upload=1', label: 'Upload Files', icon: CloudUpload, tone: 'violet' },
  { href: '/photos', label: 'Open Gallery', icon: Image, tone: 'cyan' },
  { href: '/files', label: 'Manage Files', icon: FolderOpen, tone: 'primary' },
  { href: '/settings', label: 'Server Settings', icon: Settings, tone: 'violet' },
]

export function QuickAccess() {
  return (
    <Panel>
      <PanelHeader icon={Zap} tone="warning" title="Quick Access" />
      <div className="grid flex-1 grid-cols-2 gap-3 p-5">
        {shortcuts.map((s) => (
          <Link
            key={s.href + s.label}
            href={s.href}
            className="group flex min-h-24 flex-col items-center justify-center gap-2.5 rounded-lg border border-border bg-muted/40 px-3 text-center text-sm font-medium transition-colors hover:border-primary/40 hover:bg-primary/10"
          >
            <s.icon className={cn('size-6 transition-transform group-hover:-translate-y-0.5', toneText[s.tone])} aria-hidden="true" />
            {s.label}
          </Link>
        ))}
      </div>
    </Panel>
  )
}
