'use client'

import { useRef, useState } from 'react'
import { CloudUpload, LoaderCircle } from 'lucide-react'
import { cn } from '@/lib/utils'

interface DropzoneProps {
  onFiles: (files: File[]) => Promise<void> | void
  accept?: string
  title: string
  hint: string
  highlighted?: boolean
  className?: string
}

export function Dropzone({ onFiles, accept, title, hint, highlighted, className }: DropzoneProps) {
  const inputRef = useRef<HTMLInputElement>(null)
  const [dragging, setDragging] = useState(false)
  const [busy, setBusy] = useState(false)

  async function handle(list: FileList | null) {
    if (!list || list.length === 0) return
    setBusy(true)
    try {
      await onFiles(Array.from(list))
    } finally {
      setBusy(false)
      if (inputRef.current) inputRef.current.value = ''
    }
  }

  return (
    <div
      onDragOver={(e) => {
        e.preventDefault()
        setDragging(true)
      }}
      onDragLeave={() => setDragging(false)}
      onDrop={(e) => {
        e.preventDefault()
        setDragging(false)
        handle(e.dataTransfer.files)
      }}
      className={cn(
        'flex flex-col items-center justify-center gap-3 rounded-xl border border-dashed px-6 py-8 text-center transition-colors',
        dragging || highlighted ? 'border-primary bg-primary/10' : 'border-border bg-muted/30',
        className,
      )}
    >
      <span className="flex size-12 items-center justify-center rounded-full bg-primary/12 text-primary ring-1 ring-primary/25">
        {busy ? <LoaderCircle className="size-6 animate-spin" aria-hidden="true" /> : <CloudUpload className="size-6" aria-hidden="true" />}
      </span>
      <div>
        <p className="text-sm font-medium">{busy ? 'Uploading…' : title}</p>
        <p className="mt-1 text-xs leading-relaxed text-muted-foreground">{hint}</p>
      </div>
      <button
        type="button"
        disabled={busy}
        onClick={() => inputRef.current?.click()}
        className="rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90 disabled:opacity-60"
      >
        Browse files
      </button>
      <input ref={inputRef} type="file" multiple accept={accept} className="sr-only" tabIndex={-1} aria-hidden="true" onChange={(e) => handle(e.target.files)} />
    </div>
  )
}
