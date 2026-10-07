import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App, initApp } from "./app/App";
import "./styles/theme.css";
import "./styles/app.css";

initApp();

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
