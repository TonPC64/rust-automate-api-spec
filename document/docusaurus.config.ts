import {themes as prismThemes} from 'prism-react-renderer';
import type {Config} from '@docusaurus/types';
import type * as Preset from '@docusaurus/preset-classic';

const config: Config = {
  title: 'Rust Automate API Spec',
  tagline: 'Automated OpenAPI specs from Rust code',

  url: 'https://tonpc64.github.io',
  baseUrl: process.env.DEPLOY_BASE_URL || '/',

  organizationName: 'TonPC64',
  projectName: 'rust-automate-api-spec',

  onBrokenLinks: 'throw',
  onBrokenMarkdownLinks: 'warn',

  i18n: {
    defaultLocale: 'en',
    locales: ['en'],
  },

  presets: [
    [
      'classic',
      {
        docs: {
          sidebarPath: './sidebars.ts',
        },
        blog: false,
        theme: {
          customCss: './src/css/custom.css',
        },
      } satisfies Preset.Options,
    ],
    [
      'redocusaurus',
      {
        specs: [
          {
            id: 'axum',
            spec: '../apispec/axum/openapi.yaml',
          },
          {
            id: 'actix',
            spec: '../apispec/actix/openapi.yaml',
          },
          {
            id: 'rocket',
            spec: '../apispec/rocket/openapi.yaml',
          },
        ],
      },
    ],
  ],

  themeConfig: {
    navbar: {
      title: 'Rust Automate API Spec',
      items: [
        {
          type: 'docSidebar',
          sidebarId: 'tutorialSidebar',
          position: 'left',
          label: 'Docs',
        },
      ],
    },
    prism: {
      theme: prismThemes.github,
      darkTheme: prismThemes.dracula,
      additionalLanguages: ['rust', 'toml'],
    },
  } satisfies Preset.ThemeConfig,
};

export default config;
