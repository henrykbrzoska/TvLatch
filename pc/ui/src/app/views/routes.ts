import type { Routes } from '@angular/router';
import { generatedRoutes } from './generated/routes';

/** Trasy aplikacji PC: wygenerowane (PairedTv) + ekrany TV 1:1 z PWA. */
export const appRoutes: Routes = [
  { path: '', redirectTo: 'status', pathMatch: 'full' },
  {
    path: 'pair',
    loadComponent: () => import('./tv/pair.page').then((m) => m.PairPage),
  },
  {
    path: 'status',
    loadComponent: () => import('./tv/status.page').then((m) => m.StatusPage),
  },
  {
    path: 'apps',
    loadComponent: () => import('./tv/apps.page').then((m) => m.AppsPage),
  },
  {
    path: 'schedules',
    loadComponent: () =>
      import('./tv/schedules.page').then((m) => m.SchedulesPage),
  },
  {
    path: 'journal',
    loadComponent: () => import('./tv/journal.page').then((m) => m.JournalPage),
  },
  {
    path: 'tvs',
    loadComponent: () => import('./tvs/tvs.page').then((m) => m.TvsPage),
  },
  ...generatedRoutes,
  { path: '**', redirectTo: 'status' },
];
