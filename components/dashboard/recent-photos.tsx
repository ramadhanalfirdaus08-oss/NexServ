'use client'

import Image from 'next/image'
import Link from 'next/link'
import { Images } from 'lucide-react'
import { Panel, PanelHeader } from '@/components/shared/panel'
import { usePhotos } from '@/hooks/use-nexserv'

const VISIBLE = 7

export function RecentPhotos() {
  const { data: photos } = usePhotos()
  const remaining = photos ? Math.max(0, photos.length - VISIBLE) : 0

  return (
    <Panel>
      <PanelHeader icon={Images} tone="violet" title="Recent Photos" href="/photos" />
      <div className="grid flex-1 grid-cols-3 gap-2 p-5 sm:grid-cols-4">
        {photos
          ? photos.slice(0, VISIBLE).map((p, i) => (
              <Link
                key={p.id}
                href={`/photos?photo=${p.id}`}
                className={
                  'group relative aspect-[4/3] overflow-hidden rounded-md ring-1 ring-border ' + (i >= 5 ? 'max-sm:hidden' : '')
                }
              >
                <Image
                  src={p.url || '/placeholder.svg'}
                  alt={p.title}
                  fill
                  sizes="(min-width: 1280px) 120px, 30vw"
                  className="object-cover transition-transform duration-500 group-hover:scale-105"
                />
              </Link>
            ))
          : Array.from({ length: VISIBLE }, (_, i) => <div key={i} className="aspect-[4/3] animate-pulse rounded-md bg-muted" />)}
        {photos && (
          <Link
            href="/photos"
            className="flex aspect-[4/3] flex-col items-center justify-center gap-1.5 rounded-md border border-border bg-muted/50 text-sm text-muted-foreground transition-colors hover:text-foreground"
          >
            <Images className="size-5" aria-hidden="true" />
            <span className="font-medium">+{remaining}</span>
            <span className="sr-only">more photos</span>
          </Link>
        )}
      </div>
    </Panel>
  )
}
