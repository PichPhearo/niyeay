import React from "react";
import ReactDOM from "react-dom/client";
import { Home } from "./Home";
import { LanguageProvider } from "../language/LanguageProvider";
import "../styles.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <LanguageProvider>
      <Home />
    </LanguageProvider>
  </React.StrictMode>,
);
