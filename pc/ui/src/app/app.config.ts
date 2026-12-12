import { ApplicationConfig, provideZonelessChangeDetection } from '@angular/core';
import { provideHttpClient } from '@angular/common/http';
import { provideRouter, withRouterConfig } from '@angular/router';
import { APP_CLIENT, appClient } from './core/client';
import { PairedTvStore } from './views/paired-tv/paired-tv.store';
import { TvApiService } from './core/tv-api.service';
import { appRoutes } from './views/routes';
import { I18nService } from './i18n/i18n.service';

export const appConfig: ApplicationConfig = {
  providers: [
    provideZonelessChangeDetection(),
    provideHttpClient(),
    provideRouter(
      appRoutes,
      withRouterConfig({ paramsInheritanceStrategy: 'always' }),
    ),
    { provide: APP_CLIENT, useFactory: appClient },
    PairedTvStore,
    TvApiService,
    I18nService,
  ],
};
