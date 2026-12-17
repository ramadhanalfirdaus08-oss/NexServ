import Link from 'next/link'
import { ArrowRight, type LucideIcon } from 'lucide-react'
import { cn } from '@/lib/utils'
import { toneText, type Tone } from './tone'

export function Panel({ className, children, ...props }: React.ComponentProps<'section'>) {
  return (
    <section className={cn('glass flex flex-col rounded-xl', className)} {...props}>
      {children}
    </section>
  )
}

interface PanelHeaderProps {
  icon?: LucideIcon
  tone?: Tone
  title: string
  description?: string
  href?: string
  linkLabel?: string
  action?: React.ReactNode
  className?: string
}

export function PanelHeader({
  icon: Icon,
  tone = 'primary',
  title,
  description,
  href,
  linkLabel = 'View all',
  action,
  className,
}: PanelHeaderProps) {
  return (
    <header className={cn('flex flex-wrap items-center justify-between gap-3 px-5 pt-5', className)}>
      <div className="flex min-w-0 items-center gap-2.5">
        {Icon && <Icon className={cn('size-5 shrink-0', toneText[tone])} aria-hidden="true" />}
        <div className="min-w-0">
          <h2 className="truncate text-base font-semibold tracking-tight">{title}</h2>
          {description && <p className="truncate text-xs text-muted-foreground">{description}</p>}
        </div>
      </div>
      {action}
      {href && (
        <Link
          href={href}
          className="group inline-flex items-center gap-1 rounded-md text-xs font-medium text-primary/90 transition-colors hover:text-primary focus-visible:outline-2"
        >
          {linkLabel}
          <ArrowRight className="size-3.5 transition-transform group-hover:translate-x-0.5" aria-hidden="true" />
        </Link>
      )}
    </header>
  )
}
