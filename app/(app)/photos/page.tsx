import { Suspense } from 'react'
import type { Metadata } from 'next'
import { PhotoGallery } from '@/components/photos/photo-gallery'

export const metadata: Metadata = { title: 'Photos' }

export default function PhotosPage() {
  return (
    <Suspense>
      <PhotoGallery />
    </Suspense>
  )
}
