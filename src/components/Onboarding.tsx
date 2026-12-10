import { useState } from "react";
import {
  ArrowRight,
  CheckCircle2,
  Cloud,
  ExternalLink,
  Gamepad2,
  Image as ImageIcon,
  KeyRound,
  LoaderCircle,
  Sparkles
} from "lucide-react";
import {
  completeOnboarding,
  openExternal,
  setSteamGridDbKey,
  steamGridDbStatus
} from "../lib/api";
import type { AppConfig } from "../types";

interface OnboardingProps {
  onDone: (config: AppConfig) => void;
  onNotify: (kind: "success" | "error" | "info", title: string, description?: string) => void;
}

const SGDB_KEY_URL = "https://www.steamgriddb.com/profile/preferences/api";

export function Onboarding({ onDone, onNotify }: OnboardingProps) {
  const [step, setStep] = useState(0);
  const [key, setKey] = useState("");
  const [keyConfigured, setKeyConfigured] = useState(false);
  const [busy, setBusy] = useState(false);

  async function saveKey() {
    if (key.trim().length < 16) {
      onNotify("error", "Chave incompleta", "Cole a chave completa gerada pela SteamGridDB.");
      return;
    }
    setBusy(true);
    try {
      await setSteamGridDbKey(key.trim());
      const status = await steamGridDbStatus();
      setKeyConfigured(status.configured);
      setKey("");
      onNotify("success", "SteamGridDB conectada", "As capas, heroes, logos e ícones serão buscados automaticamente.");
    } catch (reason) {
      onNotify("error", "Não foi possível salvar a chave", String(reason));
    } finally {
      setBusy(false);
    }
  }

  async function finish() {
    setBusy(true);
    try {
      const config = await completeOnboarding();
      onDone(config);
      onNotify(
        "success",
        "Tudo pronto",
        "Sua biblioteca já pode receber artes e atalhos com um clique."
      );
    } catch (reason) {
      onNotify("error", "Não foi possível concluir", String(reason));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="modal-backdrop onboarding-backdrop" role="presentation">
      <section className="onboarding" role="dialog" aria-modal="true" aria-labelledby="onboarding-title">
        <div className="onboarding__art">
          <span className="onboarding__orb onboarding__orb--one" />
          <span className="onboarding__orb onboarding__orb--two" />
          <div className="onboarding__art-content">
            <span className="onboarding__brand"><Sparkles size={18} /> GameSync</span>
            <p>Todos os seus jogos.<br /><span>Uma estante só sua.</span></p>
            <div className="onboarding__steps">
              {[0, 1, 2].map((index) => (
                <span key={index} className={index === step ? "is-active" : index < step ? "is-done" : ""} />
              ))}
            </div>
          </div>
        </div>

        <div className="onboarding__body">
          {step === 0 && (
            <>
              <span className="onboarding__eyebrow">Boas-vindas</span>
              <h2 id="onboarding-title">Sua biblioteca, agora completa.</h2>
              <p className="onboarding__lead">
                O GameSync encontra jogos instalados em vários launchers, organiza tudo em um só lugar
                e deixa cada título com a cara que ele merece na Steam.
              </p>
              <div className="onboarding__features">
                <div>
                  <span className="onboarding__feature-icon"><Gamepad2 size={18} /></span>
                  <strong>Detecta seus launchers</strong>
                  <small>Steam, Epic, GOG, Ubisoft, Rockstar, Xbox e pastas manuais.</small>
                </div>
                <div>
                  <span className="onboarding__feature-icon"><ImageIcon size={18} /></span>
                  <strong>Capas automáticas</strong>
                  <small>Busca inteligente pelo jogo, pasta e executável.</small>
                </div>
                <div>
                  <span className="onboarding__feature-icon"><Cloud size={18} /></span>
                  <strong>Saves protegidos</strong>
                  <small>Snapshots locais, backup ZIP e nuvem com um clique.</small>
                </div>
              </div>
              <div className="onboarding__footer">
                <span className="onboarding__hint">Você pode rever esta apresentação nas configurações.</span>
                <button type="button" className="button button--primary" onClick={() => setStep(1)}>
                  Continuar <ArrowRight size={16} />
                </button>
              </div>
            </>
          )}

          {step === 1 && (
            <>
              <span className="onboarding__eyebrow">Artes dos jogos</span>
              <h2 id="onboarding-title">Conheça a SteamGridDB.</h2>
              <p className="onboarding__lead">
                A SteamGridDB reúne capas verticais, heroes, logos e ícones criados pela comunidade.
                O GameSync usa a API gratuita dela para vestir os jogos que não estão na Steam.
              </p>
              <div className="onboarding__note">
                <KeyRound size={17} />
                <div>
                  <strong>Chave gratuita, opcional</strong>
                  <p>
                    Crie uma conta na SteamGridDB, gere sua chave e cole aqui. Sem chave, o GameSync
                    continua buscando artes públicas da loja da Steam e usa o nome da pasta e do
                    executável para acertar o jogo.
                  </p>
                </div>
              </div>
              <div className="onboarding__key-row">
                <input
                  type="password"
                  value={key}
                  onChange={(event) => setKey(event.target.value)}
                  placeholder={keyConfigured ? "Chave já configurada" : "Cole sua chave da SteamGridDB"}
                  aria-label="Chave da API SteamGridDB"
                  disabled={busy}
                />
                <button
                  type="button"
                  className="button button--secondary"
                  onClick={() => void saveKey()}
                  disabled={busy || key.trim().length === 0}
                >
                  {busy ? <LoaderCircle size={16} className="spin" /> : <KeyRound size={16} />}
                  Salvar
                </button>
              </div>
              {keyConfigured && (
                <p className="onboarding__success"><CheckCircle2 size={15} /> Chave configurada neste computador.</p>
              )}
              <button
                type="button"
                className="onboarding__link"
                onClick={() => void openExternal(SGDB_KEY_URL)}
              >
                Criar minha chave gratuita <ExternalLink size={13} />
              </button>
              <div className="onboarding__footer">
                <button type="button" className="button button--ghost" onClick={() => setStep(2)}>
                  Continuar sem chave
                </button>
                <button type="button" className="button button--primary" onClick={() => setStep(2)}>
                  Próximo <ArrowRight size={16} />
                </button>
              </div>
            </>
          )}

          {step === 2 && (
            <>
              <span className="onboarding__eyebrow">Tudo pronto</span>
              <h2 id="onboarding-title">Um clique, artes na Steam.</h2>
              <p className="onboarding__lead">
                Ao adicionar um jogo não Steam, o GameSync baixa as artes que faltam, copia para a
                grade da Steam e cria o atalho. Se já existir um atalho, a arte é atualizada na hora.
              </p>
              <div className="onboarding__checklist">
                <p><CheckCircle2 size={16} /> Varredura automática de launchers e pastas</p>
                <p><CheckCircle2 size={16} /> Correspondência por nome, pasta e executável</p>
                <p><CheckCircle2 size={16} /> Fallback público da Steam sem chave</p>
                <p><CheckCircle2 size={16} /> Saves com snapshots e envio automático opcional</p>
              </div>
              <div className="onboarding__note onboarding__note--soft">
                <Cloud size={17} />
                <div>
                  <strong>Nuvem mais simples</strong>
                  <p>
                    Nas configurações, use <b>Conectar Google Drive</b> para autorizar pelo navegador
                    sem montar comandos do rclone.
                  </p>
                </div>
              </div>
              <div className="onboarding__footer">
                <button type="button" className="button button--ghost" onClick={() => setStep(1)}>
                  Voltar
                </button>
                <button type="button" className="button button--primary" onClick={() => void finish()} disabled={busy}>
                  {busy ? <LoaderCircle size={16} className="spin" /> : <Sparkles size={16} />}
                  Começar a usar
                </button>
              </div>
            </>
          )}
        </div>
      </section>
    </div>
  );
}
