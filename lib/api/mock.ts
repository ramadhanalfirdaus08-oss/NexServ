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
 * In-memory mock backend. Mirrors the shape of the Axum API so the UI can be
 * developed without a running server. Mutations persist for the session only.
 */

const GB = 1024 ** 3
const MB = 1024 ** 2

const BOOTED_AT = Date.now() - (2 * 3600 + 34 * 60) * 1000

const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v))

function seededSeries(length: number, base: number, amplitude: number, seed: number) {
  return Array.from({ length }, (_, i) => {
    const wave = Math.sin((i + seed) / 3.1) * amplitude * 0.6 + Math.sin((i + seed) / 1.4) * amplitude * 0.4
    return clamp(base + wave + ((i * 7 + seed) % 5) - 2, 0, 100)
  })
}

const history = {
  cpu: seededSeries(32, 13, 6, 1),
  ram: seededSeries(32, 47, 4, 5),
  storage: seededSeries(32, 42, 1.2, 9),
  upload: seededSeries(32, 2.2, 1.1, 3).map((v) => v * MB),
  download: seededSeries(32, 1.7, 0.9, 7).map((v) => v * MB),
}

function nudge(series: number[], drift: number, min: number, max: number) {
  const last = series[series.length - 1]
  const next = clamp(last + (Math.random() - 0.5) * drift, min, max)
  series.push(next)
  series.shift()
  return next
}

export function mockServerStatus(): ServerStatus {
  return {
    state: 'online',
    hostname: 'nexserv-pixel',
    version: '1.0.0',
    uptimeSeconds: Math.floor((Date.now() - BOOTED_AT) / 1000),
    startedAt: new Date(BOOTED_AT).toISOString(),
    localAddress: '192.168.1.10',
    port: 8443,
    androidVersion: 'Android 14',
    deviceModel: 'Pixel 7 Pro',
    batteryPercent: 82,
    charging: true,
    temperatureC: 34.6,
  }
}

export function mockLiveMetrics(): LiveMetrics {
  const cpu = nudge(history.cpu, 7, 4, 85)
  const ram = nudge(history.ram, 3, 30, 92)
  const storage = nudge(history.storage, 0.2, 42.4, 43)
  const upload = nudge(history.upload, 1.2 * MB, 0.2 * MB, 9 * MB)
  const download = nudge(history.download, 1 * MB, 0.2 * MB, 9 * MB)
  const ramTotal = 12 * GB
  return {
    cpuPercent: cpu,
    ramPercent: ram,
    ramUsedBytes: (ram / 100) * ramTotal,
    ramTotalBytes: ramTotal,
    storagePercent: storage,
    uploadBytesPerSec: upload,
    downloadBytesPerSec: download,
    history: {
      cpu: [...history.cpu],
      ram: [...history.ram],
      storage: [...history.storage],
      upload: [...history.upload],
      download: [...history.download],
    },
    sampledAt: new Date().toISOString(),
  }
}

const RANGE_CONFIG: Record<PerformanceRange, { points: number; stepMs: number }> = {
  '1h': { points: 60, stepMs: 60_000 },
  '6h': { points: 72, stepMs: 5 * 60_000 },
  '24h': { points: 96, stepMs: 15 * 60_000 },
  '7d': { points: 84, stepMs: 2 * 3600_000 },
}

export function mockPerformance(range: PerformanceRange): PerformancePoint[] {
  const { points, stepMs } = RANGE_CONFIG[range]
  const now = Date.now()
  const seed = range.length * 13
  return Array.from({ length: points }, (_, i) => {
    const t = i / points
    const daily = Math.sin(t * Math.PI * 2 - Math.PI / 2) * 0.5 + 0.5
    const cpu = 22 + daily * 26 + Math.sin(i / 2.3 + seed) * 6 + Math.sin(i / 0.9) * 2.5
    const ram = 12 + daily * 9 + Math.sin(i / 3.4 + seed) * 4
    return {
      timestamp: new Date(now - (points - 1 - i) * stepMs).toISOString(),
      cpu: clamp(cpu, 2, 98),
      ram: clamp(ram, 2, 98),
    }
  })
}

export function mockStorage(): StorageSummary {
  const totalBytes = 126.8 * GB
  const categories = [
    { id: 'photos', label: 'Photos', bytes: 21.6 * GB },
    { id: 'videos', label: 'Videos', bytes: 17.9 * GB },
    { id: 'documents', label: 'Documents', bytes: 6.3 * GB },
    { id: 'apps', label: 'Apps & system', bytes: 5.8 * GB },
    { id: 'other', label: 'Other', bytes: 2.6 * GB },
  ] satisfies StorageSummary['categories']
  const usedBytes = categories.reduce((sum, c) => sum + c.bytes, 0)
  return { totalBytes, usedBytes, freeBytes: totalBytes - usedBytes, categories }
}

export const mockAlbums: Album[] = [
  { id: 'camera', name: 'Camera', count: 1842, coverUrl: '/photos/sunset.png' },
  { id: 'travel', name: 'Travel 2026', count: 316, coverUrl: '/photos/mountain.png' },
  { id: 'city', name: 'City Walks', count: 128, coverUrl: '/photos/city.png' },
  { id: 'nature', name: 'Nature', count: 204, coverUrl: '/photos/forest.png' },
  { id: 'pets', name: 'Biscuit', count: 87, coverUrl: '/photos/dog.png' },
]

const photoSeed: Omit<Photo, 'id' | 'takenAt'>[] = [
  { title: 'Golden hour, Lisbon coast', url: '/photos/sunset.png', albumId: 'camera', sizeBytes: 4.2 * MB, width: 4032, height: 3024, device: 'Pixel 7 Pro', favorite: true },
  { title: 'Skyline from the bridge', url: '/photos/city.png', albumId: 'city', sizeBytes: 5.1 * MB, width: 4032, height: 3024, device: 'Pixel 7 Pro', favorite: false },
  { title: 'Cherry blossoms', url: '/photos/blossom.png', albumId: 'nature', sizeBytes: 3.8 * MB, width: 3024, height: 4032, device: 'Galaxy S23', favorite: true },
  { title: 'Lake Moraine morning', url: '/photos/mountain.png', albumId: 'travel', sizeBytes: 6.4 * MB, width: 4032, height: 3024, device: 'Pixel 7 Pro', favorite: false },
  { title: 'Forest trail', url: '/photos/forest.png', albumId: 'nature', sizeBytes: 4.9 * MB, width: 4032, height: 3024, device: 'Pixel 7 Pro', favorite: false },
  { title: 'Cliffs at Etretat', url: '/photos/coast.png', albumId: 'travel', sizeBytes: 5.6 * MB, width: 4032, height: 3024, device: 'Galaxy S23', favorite: true },
  { title: 'Morning latte', url: '/photos/coffee.png', albumId: 'camera', sizeBytes: 2.7 * MB, width: 3024, height: 3024, device: 'Pixel 7 Pro', favorite: false },
  { title: 'Biscuit at the park', url: '/photos/dog.png', albumId: 'pets', sizeBytes: 3.3 * MB, width: 3024, height: 4032, device: 'Pixel 7 Pro', favorite: true },
]

export const mockPhotos: Photo[] = Array.from({ length: 24 }, (_, i) => {
  const base = photoSeed[i % photoSeed.length]
  return {
    ...base,
    id: `ph_${(i + 1).toString().padStart(3, '0')}`,
    title: i < photoSeed.length ? base.title : `${base.title} (${Math.floor(i / photoSeed.length) + 1})`,
    takenAt: new Date(Date.now() - i * 26 * 3600_000).toISOString(),
  }
})

const day = 86_400_000
const ago = (ms: number) => new Date(Date.now() - ms).toISOString()

export const mockFiles: FileEntry[] = [
  { id: 'f1', name: 'DCIM', kind: 'folder', path: '/', sizeBytes: 21.6 * GB, modifiedAt: ago(0.1 * day), itemCount: 2577 },
  { id: 'f2', name: 'Documents', kind: 'folder', path: '/', sizeBytes: 6.3 * GB, modifiedAt: ago(1 * day), itemCount: 412 },
  { id: 'f3', name: 'Movies', kind: 'folder', path: '/', sizeBytes: 17.9 * GB, modifiedAt: ago(4 * day), itemCount: 38 },
  { id: 'f4', name: 'Music', kind: 'folder', path: '/', sizeBytes: 3.1 * GB, modifiedAt: ago(9 * day), itemCount: 624 },
  { id: 'f5', name: 'Backups', kind: 'folder', path: '/', sizeBytes: 1.4 * GB, modifiedAt: ago(2 * day), itemCount: 14 },
  { id: 'f6', name: 'Projects', kind: 'folder', path: '/', sizeBytes: 820 * MB, modifiedAt: ago(0.4 * day), itemCount: 96 },
  { id: 'f7', name: 'tax-return-2025.pdf', kind: 'document', path: '/', sizeBytes: 2.4 * MB, modifiedAt: ago(12 * day) },
  { id: 'f8', name: 'nexserv-config.toml', kind: 'code', path: '/', sizeBytes: 3.2 * 1024, modifiedAt: ago(0.2 * day) },
  { id: 'f9', name: 'vacation-highlights.mp4', kind: 'video', path: '/', sizeBytes: 1.2 * GB, modifiedAt: ago(6 * day) },
  { id: 'f10', name: 'podcast-ep42.mp3', kind: 'audio', path: '/', sizeBytes: 58 * MB, modifiedAt: ago(3 * day) },
  { id: 'f11', name: 'site-assets.zip', kind: 'archive', path: '/', sizeBytes: 214 * MB, modifiedAt: ago(15 * day) },
  { id: 'f12', name: 'apartment-floorplan.png', kind: 'image', path: '/', sizeBytes: 1.8 * MB, modifiedAt: ago(21 * day) },
  { id: 'f13', name: 'meeting-notes.md', kind: 'document', path: '/', sizeBytes: 12 * 1024, modifiedAt: ago(0.05 * day) },
  { id: 'f14', name: 'budget-2027.xlsx', kind: 'document', path: '/', sizeBytes: 86 * 1024, modifiedAt: ago(1.5 * day) },
]

export let mockDevices: Device[] = [
  { id: 'd1', name: 'This Device', type: 'phone', os: 'Android 14', ipAddress: '192.168.1.10', status: 'online', lastSeen: ago(0), transferredBytes: 0, trusted: true, isHost: true },
  { id: 'd2', name: "Alex's Laptop", type: 'laptop', os: 'Windows 11', ipAddress: '192.168.1.12', status: 'online', lastSeen: ago(60_000), transferredBytes: 14.2 * GB, trusted: true },
  { id: 'd3', name: 'Galaxy S23', type: 'phone', os: 'Android 13', ipAddress: '192.168.1.15', status: 'online', lastSeen: ago(3 * 60_000), transferredBytes: 6.8 * GB, trusted: true },
  { id: 'd4', name: 'iPad Air', type: 'tablet', os: 'iPadOS 18', ipAddress: '192.168.1.21', status: 'idle', lastSeen: ago(42 * 60_000), transferredBytes: 2.1 * GB, trusted: true },
  { id: 'd5', name: 'Studio Desktop', type: 'desktop', os: 'Ubuntu 24.04', ipAddress: '10.8.0.4', status: 'offline', lastSeen: ago(2 * day), transferredBytes: 31.5 * GB, trusted: true },
  { id: 'd6', name: 'Living Room TV', type: 'tv', os: 'Android TV 12', ipAddress: '192.168.1.30', status: 'idle', lastSeen: ago(5 * 3600_000), transferredBytes: 48.9 * GB, trusted: false },
]

export function setMockDevices(next: Device[]) {
  mockDevices = next
}

export const mockNetwork: NetworkInfo = {
  status: 'connected',
  publicIp: '84.112.43.207',
  localIp: '192.168.1.10',
  gateway: '192.168.1.1',
  dns: ['1.1.1.1', '9.9.9.9'],
  latencyMs: 18,
  interfaces: [
    { name: 'wlan0', type: 'wifi', ipAddress: '192.168.1.10', macAddress: 'a4:c3:f0:2e:91:7b', active: true, ssid: 'Home-5G', signalPercent: 86 },
    { name: 'tun0', type: 'vpn', ipAddress: '10.8.0.1', macAddress: '—', active: true },
    { name: 'rmnet0', type: 'cellular', ipAddress: '—', macAddress: '—', active: false },
  ],
  remoteAccess: {
    enabled: true,
    method: 'tunnel',
    url: 'https://alex.nexserv.link',
    tlsEnabled: true,
    certificateExpiresAt: new Date(Date.now() + 74 * day).toISOString(),
  },
  openPorts: [
    { port: 8443, protocol: 'TCP', service: 'HTTPS (Axum)' },
    { port: 8080, protocol: 'TCP', service: 'HTTP redirect' },
    { port: 5353, protocol: 'UDP', service: 'mDNS discovery' },
    { port: 51820, protocol: 'UDP', service: 'WireGuard tunnel' },
  ],
  totals: { uploadedBytes: 182.4 * GB, downloadedBytes: 96.7 * GB },
}

export let mockSettings: ServerSettings = {
  serverName: 'nexserv-pixel',
  port: 8443,
  storageRoot: '/storage/emulated/0/NexServ',
  autoStartOnBoot: true,
  keepAwake: true,
  wifiOnly: false,
  autoBackupPhotos: true,
  thumbnailQuality: 'medium',
  requireAuth: true,
  twoFactor: false,
  httpsOnly: true,
  allowNewDevices: true,
  sessionTimeoutMinutes: 60,
  logLevel: 'info',
}

export function setMockSettings(next: ServerSettings) {
  mockSettings = next
}

export const mockNotifications: Notification[] = [
  { id: 'n1', title: 'Backup completed', body: '128 new photos backed up from Galaxy S23.', createdAt: ago(12 * 60_000), level: 'success', read: false },
  { id: 'n2', title: 'New device request', body: 'Living Room TV wants to connect.', createdAt: ago(2 * 3600_000), level: 'warning', read: false },
  { id: 'n3', title: 'Update available', body: 'NexServ 1.0.1 includes security fixes.', createdAt: ago(day), level: 'info', read: true },
]
