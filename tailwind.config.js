/** @type {import('tailwindcss').Config} */
module.exports = {
  content: [
    "./src/**/*.rs",
    "./index.html",
  ],
  theme: {
    extend: {
      colors: {
        primary: "#0ea5e9", // Sky 500
        secondary: "#334155", // Slate 700
        danger: "#e11d48", // Rose 600
        warning: "#f59e0b", // Amber 500
        success: "#10b981", // Emerald 500
      }
    },
  },
  plugins: [],
}
