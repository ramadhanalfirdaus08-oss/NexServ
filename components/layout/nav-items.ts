import { FolderClosed, Globe, Home, Image, Info, Settings, Smartphone, type LucideIcon } from 'lucide-react'

export interface NavItem {
  href: string
  label: string
  icon: LucideIcon
  description: string
}

export const navItems: NavItem[] = [
  { href: '/', label: 'Dashboard', icon: Home, description: 'Server overview and live metrics' },
  { href: '/photos', label: 'Photos', icon: Image, description: 'Gallery, albums and uploads' },
  { href: '/files', label: 'Files', icon: FolderClosed, description: 'Browse and manage stored files' },
  { href: '/devices', label: 'Devices', icon: Smartphone, description: 'Connected clients and access' },
  { href: '/network', label: 'Network', icon: Globe, description: 'Connectivity and remote access' },
  { href: '/settings', label: 'Settings', icon: Settings, description: 'Server configuration and security' },
  { href: '/about', label: 'About', icon: Info, description: 'Version and open-source details' },
]

export function isActive(pathname: string, href: string) {
  return href === '/' ? pathname === '/' : pathname === href || pathname.startsWith(`${href}/`)
}
