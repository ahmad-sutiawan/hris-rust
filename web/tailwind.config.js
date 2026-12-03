/** @type {import('tailwindcss').Config} */
export default {
  darkMode: 'class',
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      fontFamily: {
        sans: ['"IBM Plex Sans"', 'system-ui', '-apple-system', 'sans-serif'],
        mono: ['"JetBrains Mono"', 'ui-monospace', 'monospace'],
      },
      colors: {
        sap: {
          shell: '#121A26',
          shellBorder: '#223046',
          blue: '#0070F2',
          blueHover: '#005AC2',
          gold: '#E79F00',
          surface: '#FFFFFF',
          canvas: '#EEF2F6',
          border: '#CBD5E1',
        },
      },
    },
  },
  plugins: [],
};
