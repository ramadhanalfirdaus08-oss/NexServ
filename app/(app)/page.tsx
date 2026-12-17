import { ConnectedDevices } from '@/components/dashboard/connected-devices'
import { MetricCards } from '@/components/dashboard/metric-cards'
import { QuickAccess } from '@/components/dashboard/quick-access'
import { RecentPhotos } from '@/components/dashboard/recent-photos'
import { StoragePanel } from '@/components/dashboard/storage-panel'
import { SystemOverview } from '@/components/dashboard/system-overview'
import { WelcomeHeader } from '@/components/dashboard/welcome-header'

export default function DashboardPage() {
  return (
    <div className="flex flex-col gap-4 md:gap-5">
      <WelcomeHeader />
      <MetricCards />
      <div className="grid grid-cols-1 gap-4 md:gap-5 xl:grid-cols-[minmax(0,1fr)_400px]">
        <SystemOverview />
        <StoragePanel />
      </div>
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2 md:gap-5 xl:grid-cols-[1.15fr_1fr_0.95fr]">
        <RecentPhotos />
        <ConnectedDevices />
        <div className="md:col-span-2 xl:col-span-1">
          <QuickAccess />
        </div>
      </div>
    </div>
  )
}
