/**
 * Shared contract between the dashboard and the NexServ Rust + Axum backend.
 * Field names mirror the serde (snake_case → camelCase via `rename_all`) DTOs
 * exposed under `/api/v1`.
 */

export type ServerState = 'online' | 'offline' | 'degraded'

export interface ServerStatus {
  state: ServerState
  hostname: string
  version: string
  uptimeSeconds: number
  startedAt: string
  localAddress: string
  port: number
  androidVersion: string
  deviceModel: string
  batteryPercent: number
  charging: boolean
  temperatureC: number
}

export interface LiveMetrics {
  cpuPercent: number
  ramPercent: number
  ramUsedBytes: number
  ramTotalBytes: number
  storagePercent: number
  uploadBytesPerSec: number
  downloadBytesPerSec: number
  history: {
    cpu: number[]
    ram: number[]
    storage: number[]
    upload: number[]
    download: number[]
  }
  sampledAt: string
}

export type PerformanceRange = '1h' | '6h' | '24h' | '7d'

export interface PerformancePoint {
  timestamp: string
  cpu: number
  ram: number
}

export interface StorageCategory {
  id: 'photos' | 'videos' | 'documents' | 'apps' | 'other'
  label: string
  bytes: number
}

export interface StorageSummary {
  totalBytes: number
  usedBytes: number
  freeBytes: number
  categories: StorageCategory[]
}

export interface Album {
  id: string
  name: string
  count: number
  coverUrl: string
}

export interface Photo {
  id: string
  title: string
  url: string
  albumId: string
  takenAt: string
  sizeBytes: number
  width: number
  height: number
  device: string
  favorite: boolean
}

export type FileKind = 'folder' | 'image' | 'video' | 'audio' | 'document' | 'archive' | 'code' | 'other'

export interface FileEntry {
  id: string
  name: string
  kind: FileKind
  path: string
  sizeBytes: number
  modifiedAt: string
  itemCount?: number
}

export type DeviceType = 'phone' | 'laptop' | 'desktop' | 'tablet' | 'tv'

export interface Device {
  id: string
  name: string
  type: DeviceType
  os: string
  ipAddress: string
  status: 'online' | 'idle' | 'offline'
  lastSeen: string
  transferredBytes: number
  trusted: boolean
  isHost?: boolean
}

export interface NetworkInterface {
  name: string
  type: 'wifi' | 'ethernet' | 'cellular' | 'vpn'
  ipAddress: string
  macAddress: string
  active: boolean
  ssid?: string
  signalPercent?: number
}

export interface NetworkInfo {
  status: 'connected' | 'limited' | 'disconnected'
  publicIp: string
  localIp: string
  gateway: string
  dns: string[]
  latencyMs: number
  interfaces: NetworkInterface[]
  remoteAccess: {
    enabled: boolean
    method: 'tunnel' | 'port-forward' | 'tailscale'
    url: string
    tlsEnabled: boolean
    certificateExpiresAt: string
  }
  openPorts: { port: number; protocol: 'TCP' | 'UDP'; service: string }[]
  totals: { uploadedBytes: number; downloadedBytes: number }
}

export interface ServerSettings {
  serverName: string
  port: number
  storageRoot: string
  autoStartOnBoot: boolean
  keepAwake: boolean
  wifiOnly: boolean
  autoBackupPhotos: boolean
  thumbnailQuality: 'low' | 'medium' | 'high'
  requireAuth: boolean
  twoFactor: boolean
  httpsOnly: boolean
  allowNewDevices: boolean
  sessionTimeoutMinutes: number
  logLevel: 'error' | 'warn' | 'info' | 'debug' | 'trace'
}

export interface Notification {
  id: string
  title: string
  body: string
  createdAt: string
  level: 'info' | 'success' | 'warning'
  read: boolean
}
