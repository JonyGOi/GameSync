// Trava a rolagem da página enquanto um diálogo está aberto.
// Usa contador porque dois diálogos podem estar montados ao mesmo tempo
// (detalhes do jogo + gerenciador de saves): o último a fechar destrava.
let locks = 0;
let previousOverflow = "";

export function lockPageScroll(): () => void {
  if (locks === 0) {
    previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
  }
  locks += 1;
  let released = false;
  return () => {
    if (released) return;
    released = true;
    locks = Math.max(0, locks - 1);
    if (locks === 0) {
      document.body.style.overflow = previousOverflow;
    }
  };
}
