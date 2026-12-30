import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { IntroOverlay } from "./components/IntroOverlay";
import "./index.css";
import { applyAccent, applyTheme, readAccent, readTheme } from "./lib/theme";

applyTheme(readTheme());
applyAccent(readAccent());

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
    <IntroOverlay />
  </React.StrictMode>,
);
