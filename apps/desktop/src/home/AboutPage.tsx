import { getVersion } from "@tauri-apps/api/app";
import { useEffect, useState } from "react";
import { DictionaryStatus } from "../typing/DictionaryStatus";
import { Page } from "./Page";

export function AboutPage() {
  const [version, setVersion] = useState("");

  useEffect(() => {
    getVersion().then(setVersion, () => undefined);
  }, []);

  return (
    <Page title="About">
      <div className="flex max-w-prose flex-col gap-3 leading-6">
        <p>Niyeay helps you type Khmer with Latin letters and with your voice.</p>
        <p className="text-muted">
          It works without the internet. What you type is never saved or sent. Your settings and
          your own words stay on this computer.
        </p>
      </div>
      <dl className="mt-6 grid grid-cols-[auto_1fr] gap-x-8 gap-y-2 border-t border-line pt-6">
        <dt className="text-muted">Version</dt>
        <dd>{version}</dd>
        <dt className="text-muted">Dictionary</dt>
        <dd>
          <DictionaryStatus />
        </dd>
        <dt className="text-muted">License</dt>
        <dd>Apache 2.0, open source</dd>
      </dl>
    </Page>
  );
}
