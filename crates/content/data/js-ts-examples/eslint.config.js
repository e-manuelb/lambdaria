// The fixed ESLint configuration of the JavaScript/TypeScript lint mode
// (`npx eslint <file>`, ADR 034, C4 Task 1). Content PRs never change it.
//
// JavaScript files get ESLint's recommended rules; TypeScript files also get
// typescript-eslint's type-checked rules, which read the example's own
// `tsconfig.json` through the project service (that is how a floating
// promise is found).
import js from '@eslint/js';
import { defineConfig } from 'eslint/config';
import tseslint from 'typescript-eslint';

// The Node.js globals an example may use without importing them.
const node = Object.fromEntries(
  [
    'AbortController',
    'AbortSignal',
    'Buffer',
    'Event',
    'EventTarget',
    'Headers',
    'Request',
    'Response',
    'TextDecoder',
    'TextEncoder',
    'URL',
    'URLSearchParams',
    'WebSocket',
    'clearImmediate',
    'clearInterval',
    'clearTimeout',
    'console',
    'crypto',
    'fetch',
    'performance',
    'process',
    'queueMicrotask',
    'setImmediate',
    'setInterval',
    'setTimeout',
    'structuredClone',
  ].map((name) => [name, 'readonly']),
);

export default defineConfig(
  { files: ['**/*.js', '**/*.mjs', '**/*.ts', '**/*.mts'] },
  js.configs.recommended,
  { languageOptions: { globals: node } },
  {
    files: ['**/*.ts', '**/*.mts'],
    extends: [tseslint.configs.recommendedTypeChecked],
    languageOptions: { parserOptions: { projectService: true } },
  },
);
