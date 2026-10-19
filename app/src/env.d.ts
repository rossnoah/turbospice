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

/** The first-run example parsed at build time (`build/firstRun.ts`); null outside the browser build. */
declare module "virtual:tspice-first-run" {
  const snapshot: {
    file: string;
    text: string;
    lib: { searchPaths: string[]; libRoot: string | null };
    schematic: unknown;
    symbols: ({ name: string; path: string; symbol: unknown } | null)[];
  } | null;
  export default snapshot;
}
