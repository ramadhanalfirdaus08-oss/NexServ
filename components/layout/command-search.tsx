'use client'

import { useMemo, useState } from 'react'
import { useRouter } from 'next/navigation'
import { CornerDownLeft, FileText, Image as ImageIcon, Search, Smartphone } from 'lucide-react'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog'
import { mockDevices, mockFiles, mockPhotos } from '@/lib/api/mock'
import { cn } from '@/lib/utils'
import { navItems } from './nav-items'

interface Result {
  id: string
  label: string
  hint: string
  href: string
  icon: React.ComponentType<{ className?: string }>
}

const index: Result[] = [
  ...navItems.map((n) => ({ id: `nav-${n.href}`, label: n.label, hint: n.description, href: n.href, icon: n.icon })),
  ...mockFiles.map((f) => ({ id: f.id, label: f.name, hint: 'File', href: `/files?q=${encodeURIComponent(f.name)}`, icon: FileText })),
  ...mockPhotos.slice(0, 8).map((p) => ({ id: p.id, label: p.title, hint: 'Photo', href: '/photos', icon: ImageIcon })),
  ...mockDevices.map((d) => ({ id: d.id, label: d.name, hint: `${d.os} · ${d.ipAddress}`, href: '/devices', icon: Smartphone })),
]

export function CommandSearch({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  const router = useRouter()
  const [query, setQuery] = useState('')
  const [cursor, setCursor] = useState(0)

  const results = useMemo(() => {
    const q = query.trim().toLowerCase()
    const list = q ? index.filter((r) => r.label.toLowerCase().includes(q) || r.hint.toLowerCase().includes(q)) : index.slice(0, navItems.length)
    return list.slice(0, 8)
  }, [query])

  function go(result: Result | undefined) {
    if (!result) return
    onOpenChange(false)
    setQuery('')
    router.push(result.href)
  }

  function onKeyDown(e: React.KeyboardEvent<HTMLInputElement>) {
    if (e.key === 'ArrowDown') {
      e.preventDefault()
      setCursor((c) => Math.min(results.length - 1, c + 1))
    } else if (e.key === 'ArrowUp') {
      e.preventDefault()
      setCursor((c) => Math.max(0, c - 1))
    } else if (e.key === 'Enter') {
      if (e.nativeEvent.isComposing || e.keyCode === 229) return
      e.preventDefault()
      go(results[cursor])
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent showCloseButton={false} className="top-[18%] translate-y-0 gap-0 overflow-hidden border-border bg-popover p-0 sm:max-w-lg">
        <DialogTitle className="sr-only">Search NexServ</DialogTitle>
        <DialogDescription className="sr-only">Search pages, files, photos and devices.</DialogDescription>
        <div className="flex items-center gap-3 border-b border-border px-4">
          <Search className="size-4 text-muted-foreground" aria-hidden="true" />
          <input
            autoFocus
            value={query}
            onChange={(e) => {
              setQuery(e.target.value)
              setCursor(0)
            }}
            onKeyDown={onKeyDown}
            placeholder="Search pages, files, photos, devices…"
            aria-label="Search"
            className="h-12 flex-1 bg-transparent text-sm outline-none placeholder:text-muted-foreground"
          />
          <kbd className="rounded border border-border px-1.5 font-mono text-[10px] text-muted-foreground">ESC</kbd>
        </div>
        <ul className="max-h-80 overflow-y-auto p-2" role="listbox" aria-label="Results">
          {results.length === 0 && <li className="px-3 py-8 text-center text-sm text-muted-foreground">No results for “{query}”</li>}
          {results.map((r, i) => (
            <li key={r.id} role="option" aria-selected={i === cursor}>
              <button
                type="button"
                onMouseEnter={() => setCursor(i)}
                onClick={() => go(r)}
                className={cn('flex w-full items-center gap-3 rounded-md px-3 py-2 text-left text-sm', i === cursor && 'bg-accent')}
              >
                <r.icon className="size-4 shrink-0 text-muted-foreground" />
                <span className="min-w-0 flex-1 truncate">{r.label}</span>
                <span className="hidden truncate text-xs text-muted-foreground sm:block">{r.hint}</span>
                {i === cursor && <CornerDownLeft className="size-3.5 text-muted-foreground" aria-hidden="true" />}
              </button>
            </li>
          ))}
        </ul>
      </DialogContent>
    </Dialog>
  )
}
