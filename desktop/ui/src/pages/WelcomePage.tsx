import { useNavigate } from "react-router-dom";
import Card from "../components/Card";
import PageHeader from "../components/PageHeader";
import { useAppSettings } from "../i18n/AppSettingsContext";

export default function WelcomePage() {
  const { tr, patchSettings } = useAppSettings();
  const navigate = useNavigate();

  async function finish() {
    await patchSettings({ welcome_completed: true });
    navigate("/", { replace: true });
  }

  return (
    <div className="page welcome-page">
      <PageHeader title={tr("welcome.title")} lead={tr("welcome.subtitle")} />
      <nav className="welcome-step-indicator" aria-label={tr("welcome.subtitle")}>
        <span className="welcome-step is-active">01 {tr("welcome.steps.prepare")}</span>
        <span className="welcome-step-sep" aria-hidden>
          ───
        </span>
        <span className="welcome-step is-active">02 {tr("welcome.steps.referer")}</span>
        <span className="welcome-step-sep" aria-hidden>
          ───
        </span>
        <span className="welcome-step is-active">03 {tr("welcome.steps.workflow")}</span>
      </nav>
      <Card className="welcome-wizard-card">
        <div className="welcome-wizard-cols">
          <section className="welcome-wizard-pane">
            <h3>{tr("welcome.step1.title")}</h3>
            <p className="welcome-body">{tr("welcome.step1.body")}</p>
            <pre className="welcome-diagram" aria-label={tr("welcome.referer.diagram")}>
              {tr("welcome.referer.diagram")}
            </pre>
          </section>
          <section className="welcome-wizard-pane">
            <h3>{tr("welcome.step2.title")}</h3>
            <h4 className="welcome-subhead">{tr("welcome.capture.heading")}</h4>
            <p className="welcome-body">{tr("welcome.step2.capture")}</p>
            <h4 className="welcome-subhead">{tr("welcome.reelsluice.heading")}</h4>
            <p className="welcome-body">{tr("welcome.step2.reelsluice")}</p>
          </section>
        </div>
        <div className="btn-row welcome-cta-row">
          <button type="button" onClick={() => void finish()}>
            {tr("welcome.cta")}
          </button>
        </div>
      </Card>
    </div>
  );
}
