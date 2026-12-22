import { createRouter } from '@solidjs/router'
import { DetectorPage } from './pages/detector'
import { EfficiencyPage } from './pages/efficiency'
import { FluxPage } from './pages/flux'
import { HomePage } from './pages/home'
import { IrradiationPage } from './pages/irradiation'
import { MissingPage } from './pages/missing'
import { MonitorsPage } from './pages/monitors'
import { PeaksPage } from './pages/peaks'
import { SpectraPage } from './pages/spectra'

export const Router = createRouter({
  routes: [
    { path: '/', component: HomePage },
    { path: '/flux', component: FluxPage },
    { path: '/peaks', component: PeaksPage },
    { path: '/efficiency', component: EfficiencyPage },
    { path: '/spectra', component: SpectraPage },
    { path: '/irradiation', component: IrradiationPage },
    { path: '/detector', component: DetectorPage },
    { path: '/monitors', component: MonitorsPage },
    { path: '*any', component: MissingPage },
  ],
})
