/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        bg: "#121214",
        surface: "#18181C",
        mint: "#00FFCC",
        purple: "#7B2CBF",
      },
      fontFamily: {
        mono: ["JetBrains Mono", "SF Mono", "ui-monospace", "monospace"],
        sans: ["Inter", "SF Pro Display", "system-ui", "sans-serif"],
      },
    },
  },
  plugins: [],
};
