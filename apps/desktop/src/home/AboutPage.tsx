import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Button } from "../Button";
import { useTexts } from "../language/LanguageProvider";
import { usePreferences } from "../preferences/usePreferences";
import { IS_MAC } from "../system";
import { DictionaryStatus } from "../typing/DictionaryStatus";
import { NiyeaySymbol } from "../window/NiyeaySymbol";
import { Disclosure } from "./Disclosure";
import { ExternalLink } from "./ExternalLink";
import { Page } from "./Page";
import { UpdateCheck } from "./UpdateCheck";
import { noticesFrom } from "./notices";
import { VOICE_MODEL } from "./voiceModel";

/** Keep in step with `about.rs`. */
interface Licenses {
  niyeay: string;
  thirdParty: string;
  libraries: string;
}

export function AboutPage() {
  const { t } = useTexts();
  const { preferences, change } = usePreferences();
  const [version, setVersion] = useState("");
  const [licenses, setLicenses] = useState<Licenses | null>(null);

  useEffect(() => {
    getVersion().then(setVersion, () => undefined);
    invoke<Licenses>("licenses").then(setLicenses, () => undefined);
  }, []);

  return (
    <Page title={t("About")}>
      <div className="flex items-center gap-4">
        <NiyeaySymbol className="size-12 shrink-0" />
        <div>
          <p className="text-base font-semibold">Niyeay</p>
          <p className="select-text text-muted">{version && t("Version {version}", { version })}</p>
        </div>
      </div>
      {preferences?.canUpdate && (
        <div className="mt-4">
          <UpdateCheck />
        </div>
      )}
      {IS_MAC && (
        <p className="mt-4 text-muted">
          {t("Niyeay does not update by itself on a Mac yet.")}{" "}
          <ExternalLink to="releases">{t("Look for a new version")}</ExternalLink>
        </p>
      )}
      <div className="mt-6 flex max-w-prose flex-col gap-3 leading-6">
        <p>{t("Niyeay helps you type Khmer with Latin letters and with your voice.")}</p>
        <p className="text-muted">
          {t(
            "It works without the internet, and what you type stays on this computer. Only a report of a wrong word is sent, when you click “Send”. Niyeay saves only your settings, your own words and the words you pick from the suggestions, all on this computer.",
          )}
        </p>
        <div>
          <Button onClick={() => void change("set_welcomed", { on: false })}>
            {t("Show the guide again")}
          </Button>
        </div>
      </div>
      <dl className="mt-6 grid grid-cols-[auto_1fr] gap-x-8 gap-y-2 border-t border-line pt-6">
        <dt className="text-muted">{t("Dictionary")}</dt>
        <dd>
          <DictionaryStatus />
        </dd>
        <dt className="text-muted">{t("AI model for voice")}</dt>
        <dd>
          <ExternalLink to="voiceModel">{VOICE_MODEL.name}</ExternalLink>
        </dd>
        <dt className="text-muted">{t("License")}</dt>
        <dd>{t("Apache 2.0, open source")}</dd>
      </dl>
      {licenses && (
        <section aria-labelledby="licenses" className="mt-8">
          <h2 id="licenses" className="mb-1 text-muted">
            {t("Licenses")}
          </h2>
          <Disclosure title="Niyeay">
            <p className="whitespace-pre-wrap">{licenses.niyeay.trim()}</p>
          </Disclosure>
          {[licenses.thirdParty, licenses.libraries].flatMap(noticesFrom).map(({ title, paragraphs }) => (
            <Disclosure key={title} title={title}>
              {paragraphs.map((paragraph, index) => (
                <p key={index}>{paragraph}</p>
              ))}
            </Disclosure>
          ))}
        </section>
      )}
    </Page>
  );
}
