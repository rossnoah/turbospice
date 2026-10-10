interface ImportMetaEnv {
  /** PostHog project key (public; see `.env`). Analytics is off without it. */
  readonly VITE_POSTHOG_KEY?: string;
  readonly VITE_POSTHOG_HOST?: string;
  /** "1": send analytics from `vite dev` too. */
  readonly VITE_POSTHOG_DEV?: string;
  /** The published site's origin, for canonical and Open Graph URLs. */
  readonly VITE_SITE_URL?: string;
}

/** `version` from package.json. */
declare const __APP_VERSION__: string;
