import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import { initLocale } from "./lib/i18n";
import "./styles.css";

// Segurar o primeiro desenho até o idioma ser decidido evita a tela aparecer
// em português e trocar de língua meio segundo depois. `initLocale` nunca
// rejeita e termina em poucos milissegundos.
void initLocale().finally(() => {
  createRoot(document.getElementById("root")!).render(
    <StrictMode>
      <App />
    </StrictMode>
  );
});
