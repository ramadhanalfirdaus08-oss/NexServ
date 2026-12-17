'use client'

import { useMemo, useState } from 'react'
import Image from 'next/image'
import { useRouter, useSearchParams } from 'next/navigation'
import { ChevronLeft, ChevronRight, Grid2x2, Grid3x3, Heart, Upload } from 'lucide-react'
import { toast } from 'sonner'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog'
import { Dropzone } from '@/components/shared/dropzone'
import { PageHeader } from '@/components/shared/page-header'
import { Panel, PanelHeader } from '@/components/shared/panel'
import { SegmentedControl } from '@/components/shared/segmented-control'
import { useAlbums, usePhotos } from '@/hooks/use-nexserv'
import { api } from '@/lib/api/client'
import type { Photo } from '@/lib/api/types'
import { formatBytes, formatDate } from '@/lib/format'
import { cn } from '@/lib/utils'

type Filter = 'all' | 'favorites'
type Density = 'comfortable' | 'compact'

export function PhotoGallery() {
  const router = useRouter()
  const params = useSearchParams()
  const [album, setAlbum] = useState<string | undefined>()
  const [filter, setFilter] = useState<Filter>('all')
  const [density, setDensity] = useState<Density>('comfortable')
  const [showUpload, setShowUpload] = useState(false)

  const { data: albums } = useAlbums()
  const { data: photos } = usePhotos(album)

  const visible = useMemo(() => (photos ?? []).filter((p) => filter === 'all' || p.favorite), [photos, filter])
  const openId = params.get('photo')
  const openIndex = visible.findIndex((p) => p.id === openId)

  function open(photo: Photo | undefined) {
    const q = new URLSearchParams(params)
    if (photo) q.set('photo', photo.id)
    else q.delete('photo')
    router.replace(`/photos${q.size ? `?${q}` : ''}`, { scroll: false })
  }

  async function upload(files: File[]) {
    const { uploaded } = await api.photos.upload(files)
    toast.success(`${uploaded} ${uploaded === 1 ? 'photo' : 'photos'} uploaded`, { description: 'Thumbnails are being generated on the server.' })
    setShowUpload(false)
  }

  return (
    <div className="flex flex-col gap-5 pt-2">
      <PageHeader
        title="Photos"
        description="Every photo backed up from your devices, served straight from your phone."
        actions={
          <button
            type="button"
            onClick={() => setShowUpload((s) => !s)}
            aria-expanded={showUpload}
            className="inline-flex h-10 items-center gap-2 rounded-lg bg-primary px-4 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90"
          >
            <Upload className="size-4" aria-hidden="true" /> Upload
          </button>
        }
      />

      {showUpload && (
        <Dropzone
          accept="image/*,video/*"
          title="Drop photos and videos here"
          hint="JPEG, PNG, HEIC, WebP and MP4 · up to 4 GB per file"
          onFiles={upload}
          className="animate-rise"
        />
      )}

      <Panel>
        <PanelHeader title="Albums" description={`${albums?.length ?? 0} albums`} />
        <div className="scrollbar-thin flex gap-3 overflow-x-auto p-5">
          <AlbumButton active={!album} onClick={() => setAlbum(undefined)} name="All photos" count={albums?.reduce((s, a) => s + a.count, 0)} cover="/photos/coast.png" />
          {albums?.map((a) => (
            <AlbumButton key={a.id} active={album === a.id} onClick={() => setAlbum(a.id)} name={a.name} count={a.count} cover={a.coverUrl} />
          ))}
        </div>
      </Panel>

      <Panel>
        <PanelHeader
          title={album ? (albums?.find((a) => a.id === album)?.name ?? 'Album') : 'Library'}
          description={`${visible.length} items`}
          action={
            <div className="flex items-center gap-2">
              <SegmentedControl
                label="Filter photos"
                value={filter}
                onChange={setFilter}
                options={[
                  { value: 'all', label: 'All' },
                  { value: 'favorites', label: <Heart className="size-3.5" />, ariaLabel: 'Favorites' },
                ]}
              />
              <SegmentedControl
                label="Grid density"
                value={density}
                onChange={setDensity}
                options={[
                  { value: 'comfortable', label: <Grid2x2 className="size-3.5" />, ariaLabel: 'Large thumbnails' },
                  { value: 'compact', label: <Grid3x3 className="size-3.5" />, ariaLabel: 'Small thumbnails' },
                ]}
              />
            </div>
          }
        />
        <div
          className={cn(
            'grid gap-2 p-5',
            density === 'comfortable' ? 'grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 2xl:grid-cols-5' : 'grid-cols-3 sm:grid-cols-4 lg:grid-cols-6 2xl:grid-cols-8',
          )}
        >
          {photos
            ? visible.map((p) => (
                <button
                  key={p.id}
                  type="button"
                  onClick={() => open(p)}
                  className="group relative aspect-square overflow-hidden rounded-md ring-1 ring-border focus-visible:ring-2 focus-visible:ring-ring"
                >
                  <Image src={p.url || '/placeholder.svg'} alt={p.title} fill sizes="(min-width: 1024px) 20vw, 33vw" className="object-cover transition-transform duration-500 group-hover:scale-105" />
                  <span className="absolute inset-x-0 bottom-0 flex items-end justify-between bg-gradient-to-t from-background/90 to-transparent p-2 pt-8 text-left text-xs opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100">
                    <span className="truncate font-medium">{p.title}</span>
                  </span>
                  {p.favorite && <Heart className="absolute top-2 right-2 size-4 fill-foreground text-foreground drop-shadow" aria-label="Favorite" />}
                </button>
              ))
            : Array.from({ length: 10 }, (_, i) => <div key={i} className="aspect-square animate-pulse rounded-md bg-muted" />)}
          {photos && visible.length === 0 && <p className="col-span-full py-12 text-center text-sm text-muted-foreground">No favorites in this album yet.</p>}
        </div>
      </Panel>

      <Lightbox photos={visible} index={openIndex} onNavigate={(i) => open(visible[i])} onClose={() => open(undefined)} />
    </div>
  )
}

function AlbumButton({ active, onClick, name, count, cover }: { active: boolean; onClick: () => void; name: string; count?: number; cover: string }) {
  return (
    <button type="button" onClick={onClick} aria-pressed={active} className="group w-36 shrink-0 text-left sm:w-44">
      <span className={cn('relative block aspect-[4/3] overflow-hidden rounded-lg ring-1 transition', active ? 'ring-2 ring-primary' : 'ring-border group-hover:ring-foreground/30')}>
        <Image src={cover || '/placeholder.svg'} alt="" fill sizes="176px" className="object-cover" />
      </span>
      <span className={cn('mt-2 block truncate text-sm font-medium', active && 'text-primary')}>{name}</span>
      <span className="block text-xs text-muted-foreground tabular-nums">{count?.toLocaleString() ?? '—'} items</span>
    </button>
  )
}

function Lightbox({ photos, index, onNavigate, onClose }: { photos: Photo[]; index: number; onNavigate: (i: number) => void; onClose: () => void }) {
  const photo = photos[index]
  return (
    <Dialog open={index >= 0} onOpenChange={(o) => !o && onClose()}>
      <DialogContent
        className="gap-0 overflow-hidden border-border bg-popover p-0 sm:max-w-4xl"
        onKeyDown={(e) => {
          if (e.key === 'ArrowRight' && index < photos.length - 1) onNavigate(index + 1)
          if (e.key === 'ArrowLeft' && index > 0) onNavigate(index - 1)
        }}
      >
        {photo && (
          <>
            <div className="relative aspect-[4/3] bg-background">
              <Image src={photo.url || '/placeholder.svg'} alt={photo.title} fill sizes="900px" className="object-contain" />
              <button type="button" disabled={index === 0} onClick={() => onNavigate(index - 1)} aria-label="Previous photo" className="absolute top-1/2 left-3 -translate-y-1/2 rounded-full bg-background/70 p-2 backdrop-blur disabled:opacity-30">
                <ChevronLeft className="size-5" />
              </button>
              <button type="button" disabled={index === photos.length - 1} onClick={() => onNavigate(index + 1)} aria-label="Next photo" className="absolute top-1/2 right-3 -translate-y-1/2 rounded-full bg-background/70 p-2 backdrop-blur disabled:opacity-30">
                <ChevronRight className="size-5" />
              </button>
            </div>
            <div className="flex flex-col gap-1 p-5 sm:flex-row sm:items-center sm:justify-between">
              <div>
                <DialogTitle>{photo.title}</DialogTitle>
                <DialogDescription>
                  {formatDate(photo.takenAt)} · {photo.device}
                </DialogDescription>
              </div>
              <p className="font-mono text-xs text-muted-foreground">
                {photo.width}×{photo.height} · {formatBytes(photo.sizeBytes)}
              </p>
            </div>
          </>
        )}
      </DialogContent>
    </Dialog>
  )
}
