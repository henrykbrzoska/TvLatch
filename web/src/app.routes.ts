import { Routes } from '@angular/router';

export const routes: Routes = [
  { path: '', redirectTo: 'status', pathMatch: 'full' },
  {
    path: 'pair',
    loadComponent: () => import('./pages/pair.page').then((m) => m.PairPage),
  },
  {
    path: 'status',
    loadComponent: () => import('./pages/status.page').then((m) => m.StatusPage),
  },
  {
    path: 'apps',
    loadComponent: () => import('./pages/apps.page').then((m) => m.AppsPage),
  },
  {
    path: 'schedules',
    loadComponent: () =>
      import('./pages/schedules.page').then((m) => m.SchedulesPage),
  },
  {
    path: 'journal',
    loadComponent: () =>
      import('./pages/journal.page').then((m) => m.JournalPage),
  },
  { path: '**', redirectTo: 'status' },
];
