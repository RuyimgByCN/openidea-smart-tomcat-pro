import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { RunConfigFormApp } from "./RunConfigFormApp";
import { isRunConfigMode } from "./runConfigCodec";
import "./styles.css";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {isRunConfigMode() ? <RunConfigFormApp /> : <App />}
  </StrictMode>,
);
