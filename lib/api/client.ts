import * as mock from './mock'
import type {
  Album,
  Device,
  FileEntry,
  LiveMetrics,
  NetworkInfo,
  Notification,
  PerformancePoint,
  PerformanceRange,
  Photo,
  ServerSettings,
  ServerStatus,
  StorageSummary,
} from './types'

/**
 * NexServ API client.
 *
 * Talks to the Rust + Axum server at `NEXT_PUBLIC_NEXSERV_API_URL`
 * (e.g. `https://192.168.1.10:8443`). Production builds use the current origin
 * when no URL is set; development builds use in-memory mock data by default.
 */

const API_BASE_URL = process.env.NEXT_PUBLIC_NEXSERV_API_URL?.replace(/\/$/, '') ?? ''
const API_PREFIX = '/api/v1'
const TOKEN_STORAGE_KEY = 'nexserv.token'

export const isMockMode = API_BASE_URL === '' && process.env.NODE_ENV !== 'production'

export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
    public code?: string,
  ) {
    super(message)
    this.name = 'ApiError'
  }
}

function authToken(): string | null {
  if (typeof window === 'undefined') return null
  return window.sessionStorage.getItem(TOKEN_STORAGE_KEY)
}

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  const headers = new Headers(init.headers)
  if (!(init.body instanceof FormData)) headers.set('Content-Type', 'application/json')
  headers.set('Accept', 'application/json')
  const token = authToken()
  if (token) headers.set('Authorization', `Bearer ${token}`)

  const res = await fetch(`${API_BASE_URL}${API_PREFIX}${path}`, { ...init, headers })

  if (!res.ok) {
    // Axum error handlers return `{ "error": { "code", "message" } }`.
    const body = await res.json().catch(() => null)
    throw new ApiError(res.status, body?.error?.message ?? res.statusText, body?.error?.code)
  }
  if (res.status === 204) return undefined as T
  return res.json() as Promise<T>
}

const latency = <T,>(value: T, ms = 220): Promise<T> =>
  new Promise((resolve) => setTimeout(() => resolve(structuredClone(value)), ms))

export const api = {
  server: {
    status: (): Promise<ServerStatus> =>
      isMockMode ? latency(mock.mockServerStatus(), 120) : request('/server/status'),
    restart: (): Promise<void> =>
      isMockMode ? latency(undefined, 900) : request('/server/restart', { method: 'POST' }),
  },

  metrics: {
    live: (): Promise<LiveMetrics> => (isMockMode ? latency(mock.mockLiveMetrics(), 60) : request('/metrics/live')),
    performance: (range: PerformanceRange): Promise<PerformancePoint[]> =>
      isMockMode ? latency(mock.mockPerformance(range)) : request(`/metrics/performance?range=${range}`),
  },

  storage: {
    summary: (): Promise<StorageSummary> => (isMockMode ? latency(mock.mockStorage()) : request('/storage')),
  },

  photos: {
    list: (albumId?: string): Promise<Photo[]> => {
      if (!isMockMode) return request(`/photos${albumId ? `?album=${encodeURIComponent(albumId)}` : ''}`)
      return latency(albumId ? mock.mockPhotos.filter((p) => p.albumId === albumId) : mock.mockPhotos)
    },
    albums: (): Promise<Album[]> => (isMockMode ? latency(mock.mockAlbums) : request('/photos/albums')),
    upload: (files: File[]): Promise<{ uploaded: number }> => {
      if (isMockMode) return latency({ uploaded: files.length }, 1200)
      const form = new FormData()
      files.forEach((f) => form.append('files', f))
      return request('/photos', { method: 'POST', body: form })
    },
  },

  files: {
    list: (path = '/'): Promise<FileEntry[]> =>
      isMockMode
        ? latency(mock.mockFiles.filter((f) => f.path === path))
        : request(`/files?path=${encodeURIComponent(path)}`),
    upload: (path: string, files: File[]): Promise<{ uploaded: number }> => {
      if (isMockMode) return latency({ uploaded: files.length }, 1200)
      const form = new FormData()
      form.append('path', path)
      files.forEach((f) => form.append('files', f))
      return request('/files', { method: 'POST', body: form })
    },
    createFolder: (path: string, name: string): Promise<FileEntry> =>
      isMockMode
        ? latency({
            id: crypto.randomUUID(),
            name,
            kind: 'folder' as const,
            path,
            sizeBytes: 0,
            modifiedAt: new Date().toISOString(),
            itemCount: 0,
          })
        : request('/files/folders', { method: 'POST', body: JSON.stringify({ path, name }) }),
    remove: (id: string): Promise<void> =>
      isMockMode ? latency(undefined) : request(`/files/${encodeURIComponent(id)}`, { method: 'DELETE' }),
  },

  devices: {
    list: (): Promise<Device[]> => (isMockMode ? latency(mock.mockDevices) : request('/devices')),
    setTrusted: (id: string, trusted: boolean): Promise<Device> => {
      if (!isMockMode) return request(`/devices/${id}`, { method: 'PATCH', body: JSON.stringify({ trusted }) })
      const next = mock.mockDevices.map((d) => (d.id === id ? { ...d, trusted } : d))
      mock.setMockDevices(next)
      return latency(next.find((d) => d.id === id)!)
    },
    revoke: (id: string): Promise<void> => {
      if (!isMockMode) return request(`/devices/${id}`, { method: 'DELETE' })
      mock.setMockDevices(mock.mockDevices.filter((d) => d.id !== id))
      return latency(undefined)
    },
  },

  network: {
    info: (): Promise<NetworkInfo> => (isMockMode ? latency(mock.mockNetwork) : request('/network')),
  },

  settings: {
    get: (): Promise<ServerSettings> => (isMockMode ? latency(mock.mockSettings) : request('/settings')),
    update: (patch: Partial<ServerSettings>): Promise<ServerSettings> => {
      if (!isMockMode) return request('/settings', { method: 'PATCH', body: JSON.stringify(patch) })
      mock.setMockSettings({ ...mock.mockSettings, ...patch })
      return latency(mock.mockSettings, 400)
    },
  },

  notifications: {
    list: (): Promise<Notification[]> =>
      isMockMode ? latency(mock.mockNotifications) : request('/notifications'),
  },
}

export type NexServApi = typeof api
