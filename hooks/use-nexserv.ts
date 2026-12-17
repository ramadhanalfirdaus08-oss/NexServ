'use client'

import useSWR from 'swr'
import { api } from '@/lib/api/client'
import type { PerformanceRange } from '@/lib/api/types'

export function useServerStatus() {
  return useSWR('server/status', api.server.status, { refreshInterval: 10_000 })
}

export function useLiveMetrics() {
  return useSWR('metrics/live', api.metrics.live, { refreshInterval: 2_000, keepPreviousData: true })
}

export function usePerformance(range: PerformanceRange) {
  return useSWR(['metrics/performance', range], () => api.metrics.performance(range), {
    keepPreviousData: true,
  })
}

export function useStorage() {
  return useSWR('storage', api.storage.summary)
}

export function usePhotos(albumId?: string) {
  return useSWR(['photos', albumId ?? 'all'], () => api.photos.list(albumId), { keepPreviousData: true })
}

export function useAlbums() {
  return useSWR('photos/albums', api.photos.albums)
}

export function useFiles(path = '/') {
  return useSWR(['files', path], () => api.files.list(path))
}

export function useDevices() {
  return useSWR('devices', api.devices.list)
}

export function useNetwork() {
  return useSWR('network', api.network.info)
}

export function useSettings() {
  return useSWR('settings', api.settings.get)
}

export function useNotifications() {
  return useSWR('notifications', api.notifications.list)
}
