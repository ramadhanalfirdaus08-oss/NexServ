import { Suspense } from 'react'
import type { Metadata } from 'next'
import { FileManager } from '@/components/files/file-manager'

export const metadata: Metadata = { title: 'Files' }

export default function FilesPage() {
  return (
    <Suspense>
      <FileManager />
    </Suspense>
  )
}
