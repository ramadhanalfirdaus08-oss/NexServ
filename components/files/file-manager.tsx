'use client'

import { useMemo, useState } from 'react'
import { useSearchParams } from 'next/navigation'
import {
  ArrowDown,
  ArrowUp,
  ChevronRight,
  File,
  FileArchive,
  FileAudio,
  FileCode,
  FileImage,
  FileText,
  FileVideo,
  Folder,
  FolderPlus,
  HardDrive,
  LayoutGrid,
  List,
  MoreHorizontal,
  Search,
  Trash2,
  Download,
  Upload,
} from 'lucide-react'
import { toast } from 'sonner'
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { Dropzone } from '@/components/shared/dropzone'
import { PageHeader } from '@/components/shared/page-header'
import { Panel } from '@/components/shared/panel'
import { SegmentedControl } from '@/components/shared/segmented-control'
import { toneText, type Tone } from '@/components/shared/tone'
import { useFiles } from '@/hooks/use-nexserv'
import { api } from '@/lib/api/client'
import type { FileEntry, FileKind } from '@/lib/api/types'
import { formatBytes, formatRelative } from '@/lib/format'
import { cn } from '@/lib/utils'

const kindIcon: Record<FileKind, { icon: typeof File; tone: Tone }> = {
  folder: { icon: Folder, tone: 'primary' },
  image: { icon: FileImage, tone: 'violet' },
  video: { icon: FileVideo, tone: 'cyan' },
  audio: { icon: FileAudio, tone: 'success' },
  document: { icon: FileText, tone: 'primary' },
  archive: { icon: FileArchive, tone: 'warning' },
  code: { icon: FileCode, tone: 'cyan' },
  other: { icon: File, tone: 'muted' },
}

type SortKey = 'name' | 'sizeBytes' | 'modifiedAt'
type View = 'list' | 'grid'

const inputClass =
  'h-10 rounded-lg border border-border bg-background/40 px-3 text-sm outline-none transition-colors placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/30'

export function FileManager() {
  const params = useSearchParams()
  const [path, setPath] = useState('/')
  const [query, setQuery] = useState(params.get('q') ?? '')
  const [sort, setSort] = useState<{ key: SortKey; dir: 'asc' | 'desc' }>({ key: 'name', dir: 'asc' })
  const [view, setView] = useState<View>('list')
  const [showUpload, setShowUpload] = useState(params.get('upload') === '1')
  const [folderOpen, setFolderOpen] = useState(false)
  const [folderName, setFolderName] = useState('')

  const { data: files, mutate } = useFiles(path)

  const entries = useMemo(() => {
    const q = query.trim().toLowerCase()
    const list = (files ?? []).filter((f) => !q || f.name.toLowerCase().includes(q))
    return list.sort((a, b) => {
      if (a.kind === 'folder' && b.kind !== 'folder') return -1
      if (b.kind === 'folder' && a.kind !== 'folder') return 1
      const av = a[sort.key]
      const bv = b[sort.key]
      const cmp = typeof av === 'number' && typeof bv === 'number' ? av - bv : String(av).localeCompare(String(bv))
      return sort.dir === 'asc' ? cmp : -cmp
    })
  }, [files, query, sort])

  const segments = path.split('/').filter(Boolean)
  const totalSize = (files ?? []).reduce((s, f) => s + f.sizeBytes, 0)

  function toggleSort(key: SortKey) {
    setSort((s) => (s.key === key ? { key, dir: s.dir === 'asc' ? 'desc' : 'asc' } : { key, dir: key === 'name' ? 'asc' : 'desc' }))
  }

  function openEntry(f: FileEntry) {
    if (f.kind === 'folder') {
      setPath(`${path === '/' ? '' : path}/${f.name}`)
      setQuery('')
    } else {
      toast(`Downloading ${f.name}`, { description: formatBytes(f.sizeBytes) })
    }
  }

  async function upload(list: File[]) {
    const { uploaded } = await api.files.upload(path, list)
    const now = new Date().toISOString()
    await mutate(
      (prev = []) => [
        ...prev,
        ...list.map((f) => ({ id: crypto.randomUUID(), name: f.name, kind: guessKind(f.type), path, sizeBytes: f.size, modifiedAt: now })),
      ],
      { revalidate: false },
    )
    toast.success(`${uploaded} ${uploaded === 1 ? 'file' : 'files'} uploaded to ${path}`)
    setShowUpload(false)
  }

  async function createFolder(e: React.FormEvent) {
    e.preventDefault()
    const name = folderName.trim()
    if (!name) return
    if (/[\\/]/.test(name)) {
      toast.error('Folder names cannot contain slashes')
      return
    }
    const folder = await api.files.createFolder(path, name)
    await mutate((prev = []) => [...prev, folder], { revalidate: false })
    toast.success(`Created folder “${name}”`)
    setFolderName('')
    setFolderOpen(false)
  }

  async function remove(f: FileEntry) {
    await api.files.remove(f.id)
    await mutate((prev = []) => prev.filter((x) => x.id !== f.id), { revalidate: false })
    toast.success(`Deleted ${f.name}`)
  }

  return (
    <div className="flex flex-col gap-5 pt-2">
      <PageHeader
        title="Files"
        description="Browse, organise and share everything stored on your NexServ device."
        actions={
          <>
            <button
              type="button"
              onClick={() => setFolderOpen(true)}
              className="inline-flex h-10 items-center gap-2 rounded-lg border border-border bg-muted/40 px-4 text-sm font-medium transition-colors hover:bg-muted"
            >
              <FolderPlus className="size-4" aria-hidden="true" /> New folder
            </button>
            <button
              type="button"
              onClick={() => setShowUpload((s) => !s)}
              aria-expanded={showUpload}
              className="inline-flex h-10 items-center gap-2 rounded-lg bg-primary px-4 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90"
            >
              <Upload className="size-4" aria-hidden="true" /> Upload
            </button>
          </>
        }
      />

      {showUpload && <Dropzone title={`Upload to ${path}`} hint="Drag files here or browse · files stream directly to device storage" onFiles={upload} className="animate-rise" />}

      <Panel>
        <div className="flex flex-col gap-3 border-b border-border p-4 md:flex-row md:items-center md:justify-between">
          <nav aria-label="Breadcrumb" className="flex min-w-0 items-center gap-1 text-sm">
            <button type="button" onClick={() => setPath('/')} className="flex items-center gap-1.5 rounded-md px-1.5 py-1 text-muted-foreground hover:text-foreground">
              <HardDrive className="size-4" aria-hidden="true" /> Storage
            </button>
            {segments.map((seg, i) => (
              <span key={seg + i} className="flex min-w-0 items-center gap-1">
                <ChevronRight className="size-3.5 shrink-0 text-muted-foreground" aria-hidden="true" />
                <button
                  type="button"
                  onClick={() => setPath(`/${segments.slice(0, i + 1).join('/')}`)}
                  aria-current={i === segments.length - 1 ? 'page' : undefined}
                  className="truncate rounded-md px-1.5 py-1 font-medium hover:text-primary"
                >
                  {seg}
                </button>
              </span>
            ))}
          </nav>
          <div className="flex items-center gap-2">
            <label className="relative flex-1 md:w-64 md:flex-none">
              <span className="sr-only">Search files</span>
              <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
              <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search in folder…" className={cn(inputClass, 'w-full pl-9')} />
            </label>
            <SegmentedControl
              label="View"
              value={view}
              onChange={setView}
              className="h-10"
              options={[
                { value: 'list', label: <List className="size-4" />, ariaLabel: 'List view' },
                { value: 'grid', label: <LayoutGrid className="size-4" />, ariaLabel: 'Grid view' },
              ]}
            />
          </div>
        </div>

        {!files ? (
          <div className="flex flex-col gap-2 p-4">
            {Array.from({ length: 6 }, (_, i) => (
              <div key={i} className="h-12 animate-pulse rounded-md bg-muted" />
            ))}
          </div>
        ) : entries.length === 0 ? (
          <div className="flex flex-col items-center gap-2 px-6 py-16 text-center">
            <Folder className="size-8 text-muted-foreground" aria-hidden="true" />
            <p className="text-sm font-medium">{query ? `No matches for “${query}”` : 'This folder is empty'}</p>
            <p className="text-xs text-muted-foreground">{query ? 'Try a different search term.' : 'Upload files or create a folder to get started.'}</p>
          </div>
        ) : view === 'list' ? (
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="text-left text-xs text-muted-foreground">
                  <SortHeader label="Name" active={sort.key === 'name'} dir={sort.dir} onClick={() => toggleSort('name')} className="pl-5" />
                  <SortHeader label="Size" active={sort.key === 'sizeBytes'} dir={sort.dir} onClick={() => toggleSort('sizeBytes')} className="hidden w-32 sm:table-cell" />
                  <SortHeader label="Modified" active={sort.key === 'modifiedAt'} dir={sort.dir} onClick={() => toggleSort('modifiedAt')} className="hidden w-40 md:table-cell" />
                  <th className="w-14 pr-3">
                    <span className="sr-only">Actions</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {entries.map((f) => {
                  const k = kindIcon[f.kind]
                  return (
                    <tr key={f.id} className="border-t border-border/60 transition-colors hover:bg-muted/50">
                      <td className="py-2.5 pl-5">
                        <button type="button" onClick={() => openEntry(f)} className="flex min-w-0 items-center gap-3 text-left">
                          <k.icon className={cn('size-5 shrink-0', toneText[k.tone], f.kind === 'folder' && 'fill-primary/20')} aria-hidden="true" />
                          <span className="min-w-0">
                            <span className="block truncate font-medium">{f.name}</span>
                            <span className="block text-xs text-muted-foreground sm:hidden">
                              {f.kind === 'folder' ? `${f.itemCount ?? 0} items` : formatBytes(f.sizeBytes)} · {formatRelative(f.modifiedAt)}
                            </span>
                          </span>
                        </button>
                      </td>
                      <td className="hidden py-2.5 font-mono text-xs text-muted-foreground tabular-nums sm:table-cell">
                        {f.kind === 'folder' ? `${(f.itemCount ?? 0).toLocaleString()} items` : formatBytes(f.sizeBytes)}
                      </td>
                      <td className="hidden py-2.5 text-muted-foreground md:table-cell">{formatRelative(f.modifiedAt)}</td>
                      <td className="py-2.5 pr-3 text-right">
                        <EntryMenu entry={f} onOpen={() => openEntry(f)} onDelete={() => remove(f)} />
                      </td>
                    </tr>
                  )
                })}
              </tbody>
            </table>
          </div>
        ) : (
          <div className="grid grid-cols-2 gap-3 p-4 sm:grid-cols-3 lg:grid-cols-5 2xl:grid-cols-7">
            {entries.map((f) => {
              const k = kindIcon[f.kind]
              return (
                <div key={f.id} className="group relative flex flex-col items-center gap-2 rounded-lg border border-border bg-muted/30 p-4 text-center transition-colors hover:border-primary/40">
                  <button type="button" onClick={() => openEntry(f)} className="flex w-full flex-col items-center gap-2">
                    <k.icon className={cn('size-9', toneText[k.tone], f.kind === 'folder' && 'fill-primary/20')} aria-hidden="true" />
                    <span className="w-full truncate text-sm font-medium">{f.name}</span>
                    <span className="text-xs text-muted-foreground">{f.kind === 'folder' ? `${f.itemCount ?? 0} items` : formatBytes(f.sizeBytes)}</span>
                  </button>
                  <div className="absolute top-1 right-1">
                    <EntryMenu entry={f} onOpen={() => openEntry(f)} onDelete={() => remove(f)} />
                  </div>
                </div>
              )
            })}
          </div>
        )}

        <div className="flex items-center justify-between border-t border-border px-5 py-3 text-xs text-muted-foreground">
          <span>{entries.length} items</span>
          <span className="font-mono tabular-nums">{formatBytes(totalSize)}</span>
        </div>
      </Panel>

      <Dialog open={folderOpen} onOpenChange={setFolderOpen}>
        <DialogContent className="border-border bg-popover sm:max-w-sm">
          <form onSubmit={createFolder} className="flex flex-col gap-4">
            <DialogHeader>
              <DialogTitle>New folder</DialogTitle>
              <DialogDescription>Create a folder in {path}</DialogDescription>
            </DialogHeader>
            <label className="flex flex-col gap-1.5 text-sm">
              Folder name
              <input autoFocus maxLength={120} value={folderName} onChange={(e) => setFolderName(e.target.value)} placeholder="e.g. Receipts" className={inputClass} />
            </label>
            <DialogFooter>
              <button type="button" onClick={() => setFolderOpen(false)} className="h-9 rounded-lg px-4 text-sm text-muted-foreground hover:text-foreground">
                Cancel
              </button>
              <button type="submit" disabled={!folderName.trim()} className="h-9 rounded-lg bg-primary px-4 text-sm font-medium text-primary-foreground disabled:opacity-50">
                Create
              </button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
    </div>
  )
}

function SortHeader({ label, active, dir, onClick, className }: { label: string; active: boolean; dir: 'asc' | 'desc'; onClick: () => void; className?: string }) {
  const Icon = dir === 'asc' ? ArrowUp : ArrowDown
  return (
    <th className={cn('py-3 font-medium', className)} aria-sort={active ? (dir === 'asc' ? 'ascending' : 'descending') : 'none'}>
      <button type="button" onClick={onClick} className={cn('inline-flex items-center gap-1 hover:text-foreground', active && 'text-foreground')}>
        {label}
        {active && <Icon className="size-3" aria-hidden="true" />}
      </button>
    </th>
  )
}

function EntryMenu({ entry, onOpen, onDelete }: { entry: FileEntry; onOpen: () => void; onDelete: () => void }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger className="rounded-md p-1.5 text-muted-foreground hover:bg-muted hover:text-foreground" aria-label={`Actions for ${entry.name}`}>
        <MoreHorizontal className="size-4" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-44">
        <DropdownMenuItem onClick={onOpen}>
          {entry.kind === 'folder' ? <Folder /> : <Download />} {entry.kind === 'folder' ? 'Open' : 'Download'}
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem variant="destructive" onClick={onDelete}>
          <Trash2 /> Delete
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

function guessKind(mime: string): FileKind {
  if (mime.startsWith('image/')) return 'image'
  if (mime.startsWith('video/')) return 'video'
  if (mime.startsWith('audio/')) return 'audio'
  if (mime.includes('zip') || mime.includes('tar')) return 'archive'
  if (mime.includes('pdf') || mime.startsWith('text/')) return 'document'
  return 'other'
}
