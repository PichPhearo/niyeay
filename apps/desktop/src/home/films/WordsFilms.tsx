import { useTexts } from "../../language/LanguageProvider";
import { DESKTOP, Desktop } from "./Desktop";
import type { DesktopScene } from "./Desktop";
import { Film } from "./Film";
import { together } from "./steps";
import type { Step } from "./steps";
import { BSR } from "./words";

const LATIN = "bsr";
const KHMER = "បងស្រី";

interface AddScene extends DesktopScene {
  /** What is typed in the dialog, or `null` when it is closed. */
  form: { latin: string; khmer: string } | null;
}
const ADD_STEPS: Step<AddScene>[] = [
  { milliseconds: 900 },
  { milliseconds: 800, form: { latin: LATIN, khmer: "" } },
  { milliseconds: 900, form: { latin: LATIN, khmer: KHMER } },
  { milliseconds: 800, mouse: { on: '[data-spot="save"]' } },
  { milliseconds: 200, isClick: true },
  { milliseconds: 900, form: null, box: { words: [] } },
  { milliseconds: 2600, box: { words: [LATIN], suggestions: BSR } },
];

function Field({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <p className="mb-1.5 text-base font-medium">{label}</p>
      <p className="h-11 rounded-lg bg-page px-3 font-khmer text-xl leading-11 ring-1 ring-line">
        {value}
      </p>
    </div>
  );
}

const WORDS = [
  [LATIN, KHMER],
  ["sokha", "សុខា"],
] as const;

interface FileScene {
  isFull: boolean;
  /** Where the file is. */
  file: "none" | "saved" | "moved";
  computer: "This computer" | "Another computer";
}
const EXPORT = { on: '[data-spot="Export"]' };
const IMPORT = { on: '[data-spot="Import"]' };
const FILE_STEPS: Step<FileScene>[] = [
  { milliseconds: 1000, mouse: EXPORT },
  { milliseconds: 200, isClick: true },
  { milliseconds: 1700, file: "saved" },
  { milliseconds: 1500, file: "moved", isFull: false, computer: "Another computer" },
  { milliseconds: 800, mouse: IMPORT },
  { milliseconds: 200, isClick: true },
  { milliseconds: 2400, isFull: true },
];

const [ADD, FILES] = together(ADD_STEPS, FILE_STEPS);

function MyWords({ isFull, file, computer }: FileScene) {
  const { t } = useTexts();
  return (
    <div className="flex h-full flex-col px-10 pt-6">
      <p className="mb-2 text-base text-muted">{t(computer)}</p>
      <div className="h-44 rounded-xl bg-surface p-4 ring-1 ring-line">
        <div className="flex items-center gap-2 text-lg font-medium">
          <span className="mr-auto">{t("My Words")}</span>
          {(["Import", "Export"] as const).map((name) => (
            <span
              key={name}
              data-spot={name}
              className="flex h-9 items-center rounded-lg px-3 text-base ring-1 ring-line"
            >
              {t(name)}
            </span>
          ))}
        </div>
        {isFull && (
          <ul className="mt-2 animate-fade motion-reduce:animate-none">
            {WORDS.map(([latin, khmer]) => (
              <li key={latin} className="flex h-12 items-center border-b border-line text-lg last:border-0">
                <span className="w-32 font-medium">{latin}</span>
                <span className="font-khmer text-xl">{khmer}</span>
              </li>
            ))}
          </ul>
        )}
      </div>
      {file !== "none" && (
        <p className="mt-5 flex animate-fade items-center gap-2 self-center rounded-lg bg-surface px-4 py-2 text-base ring-1 ring-line motion-reduce:animate-none">
          <svg
            viewBox="0 0 16 16"
            className="size-5 fill-none stroke-current stroke-[1.5]"
            strokeLinejoin="round"
          >
            <path d="M4 2h5l3.5 3.5V14H4zM9 2v3.5h3.5" />
          </svg>
          {t("Your words")}
        </p>
      )}
    </div>
  );
}

export function WordsFilms() {
  const { t } = useTexts();
  return (
    <>
      <Film<AddScene>
        title={t("Add word")}
        text={t("For names and short forms. What you add always comes first.")}
        first={{ ...DESKTOP, chat: null, form: { latin: "", khmer: "" } }}
        steps={ADD}
        still={6}
      >
        {(scene) => (
          <>
            <Desktop scene={scene} />
            {scene.form && (
              <div className="absolute inset-x-14 top-4 z-10 flex flex-col gap-4 rounded-2xl bg-surface p-5 shadow-dialog">
                <Field label={t("When I type")} value={scene.form.latin} />
                <Field label={t("Write in Khmer")} value={scene.form.khmer} />
                <span
                  data-spot="save"
                  className="self-end rounded-lg bg-accent px-4 py-1.5 text-base font-medium text-on-accent"
                >
                  {t("Save")}
                </span>
              </div>
            )}
          </>
        )}
      </Film>
      <Film<FileScene>
        title={t("Export and Import")}
        text={t("Export saves your words in a file. Import adds them, also on another computer.")}
        first={{ isFull: true, file: "none", computer: "This computer" }}
        steps={FILES}
        still={2}
      >
        {(scene) => <MyWords {...scene} />}
      </Film>
    </>
  );
}
