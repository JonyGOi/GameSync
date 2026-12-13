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
import { useI18n } from "../lib/i18n";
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
  const { t } = useI18n();

  async function saveKey() {
    if (key.trim().length < 16) {
      onNotify("error", t("onboarding.key.incompleteTitle"), t("onboarding.key.incompleteBody"));
      return;
    }
    setBusy(true);
    try {
      await setSteamGridDbKey(key.trim());
      const status = await steamGridDbStatus();
      setKeyConfigured(status.configured);
      setKey("");
      onNotify("success", t("onboarding.key.savedTitle"), t("onboarding.key.savedBody"));
    } catch (reason) {
      onNotify("error", t("onboarding.key.errorTitle"), String(reason));
    } finally {
      setBusy(false);
    }
  }

  async function finish() {
    setBusy(true);
    try {
      const config = await completeOnboarding();
      onDone(config);
      onNotify("success", t("onboarding.done.title"), t("onboarding.done.body"));
    } catch (reason) {
      onNotify("error", t("onboarding.doneError.title"), String(reason));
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
            <p>
              {t("onboarding.art.line1")}
              <br />
              <span>{t("onboarding.art.line2")}</span>
            </p>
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
              <span className="onboarding__eyebrow">{t("onboarding.welcome.eyebrow")}</span>
              <h2 id="onboarding-title">{t("onboarding.welcome.title")}</h2>
              <p className="onboarding__lead">{t("onboarding.welcome.lead")}</p>
              <div className="onboarding__features">
                <div>
                  <span className="onboarding__feature-icon"><Gamepad2 size={18} /></span>
                  <strong>{t("onboarding.welcome.launchers.title")}</strong>
                  <small>{t("onboarding.welcome.launchers.description")}</small>
                </div>
                <div>
                  <span className="onboarding__feature-icon"><ImageIcon size={18} /></span>
                  <strong>{t("onboarding.welcome.artwork.title")}</strong>
                  <small>{t("onboarding.welcome.artwork.description")}</small>
                </div>
                <div>
                  <span className="onboarding__feature-icon"><Cloud size={18} /></span>
                  <strong>{t("onboarding.welcome.saves.title")}</strong>
                  <small>{t("onboarding.welcome.saves.description")}</small>
                </div>
              </div>
              <div className="onboarding__footer">
                <span className="onboarding__hint">{t("onboarding.welcome.hint")}</span>
                <button type="button" className="button button--primary" onClick={() => setStep(1)}>
                  {t("onboarding.welcome.continue")} <ArrowRight size={16} />
                </button>
              </div>
            </>
          )}

          {step === 1 && (
            <>
              <span className="onboarding__eyebrow">{t("onboarding.artwork.eyebrow")}</span>
              <h2 id="onboarding-title">{t("onboarding.artwork.title")}</h2>
              <p className="onboarding__lead">{t("onboarding.artwork.lead")}</p>
              <div className="onboarding__note">
                <KeyRound size={17} />
                <div>
                  <strong>{t("onboarding.key.title")}</strong>
                  <p>{t("onboarding.key.description")}</p>
                </div>
              </div>
              <div className="onboarding__key-row">
                <input
                  type="password"
                  value={key}
                  onChange={(event) => setKey(event.target.value)}
                  placeholder={keyConfigured ? t("onboarding.key.placeholderConfigured") : t("onboarding.key.placeholder")}
                  aria-label={t("onboarding.key.ariaLabel")}
                  disabled={busy}
                />
                <button
                  type="button"
                  className="button button--secondary"
                  onClick={() => void saveKey()}
                  disabled={busy || key.trim().length === 0}
                >
                  {busy ? <LoaderCircle size={16} className="spin" /> : <KeyRound size={16} />}
                  {t("onboarding.key.save")}
                </button>
              </div>
              {keyConfigured && (
                <p className="onboarding__success">
                  <CheckCircle2 size={15} /> {t("onboarding.key.configured")}
                </p>
              )}
              <button
                type="button"
                className="onboarding__link"
                onClick={() => void openExternal(SGDB_KEY_URL)}
              >
                {t("onboarding.key.create")} <ExternalLink size={13} />
              </button>
              <div className="onboarding__footer">
                <button type="button" className="button button--ghost" onClick={() => setStep(2)}>
                  {t("onboarding.key.skip")}
                </button>
                <button type="button" className="button button--primary" onClick={() => setStep(2)}>
                  {t("onboarding.next")} <ArrowRight size={16} />
                </button>
              </div>
            </>
          )}

          {step === 2 && (
            <>
              <span className="onboarding__eyebrow">{t("onboarding.ready.eyebrow")}</span>
              <h2 id="onboarding-title">{t("onboarding.ready.title")}</h2>
              <p className="onboarding__lead">{t("onboarding.ready.lead")}</p>
              <div className="onboarding__checklist">
                <p><CheckCircle2 size={16} /> {t("onboarding.ready.checkScan")}</p>
                <p><CheckCircle2 size={16} /> {t("onboarding.ready.checkMatch")}</p>
                <p><CheckCircle2 size={16} /> {t("onboarding.ready.checkFallback")}</p>
                <p><CheckCircle2 size={16} /> {t("onboarding.ready.checkSaves")}</p>
              </div>
              <div className="onboarding__note onboarding__note--soft">
                <Cloud size={17} />
                <div>
                  <strong>{t("onboarding.ready.cloudTitle")}</strong>
                  <p>{t("onboarding.ready.cloudDescription")}</p>
                </div>
              </div>
              <div className="onboarding__footer">
                <button type="button" className="button button--ghost" onClick={() => setStep(1)}>
                  {t("onboarding.back")}
                </button>
                <button type="button" className="button button--primary" onClick={() => void finish()} disabled={busy}>
                  {busy ? <LoaderCircle size={16} className="spin" /> : <Sparkles size={16} />}
                  {t("onboarding.ready.start")}
                </button>
              </div>
            </>
          )}
        </div>
      </section>
    </div>
  );
}
