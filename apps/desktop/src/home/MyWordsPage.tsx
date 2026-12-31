import { useRef, useState } from "react";
import { Button } from "../Button";
import { useTexts } from "../language/LanguageProvider";
import { ReportDialog } from "../report/ReportDialog";
import { Page } from "./Page";
import { WordDialog } from "./WordDialog";
import { WordRow } from "./WordRow";
import { WordsFilms } from "./films/WordsFilms";
import { useOwnWords } from "./useOwnWords";
import type { OwnWord } from "./useOwnWords";

export function MyWordsPage() {
  const { t, message } = useTexts();
  const searchField = useRef<HTMLInputElement>(null);
  const [search, setSearch] = useState("");
  const { words, error, notice, save, remove, exportAll, importFile } = useOwnWords(search);
  /** The word in the dialog, "new" for another one, or `null` when it is closed. */
  const [edited, setEdited] = useState<OwnWord | "new" | null>(null);
  const [isReporting, setIsReporting] = useState(false);
  const isEmpty = words?.length === 0 && search === "";

  return (
    <Page
      title={t("My Words")}
      help={<WordsFilms />}
      action={
        <div className="flex gap-2">
          <Button onClick={() => void importFile()}>{t("Import")}</Button>
          <Button disabled={isEmpty} onClick={() => void exportAll()}>
            {t("Export")}
          </Button>
          <Button isMain onClick={() => setEdited("new")}>
            {t("Add word")}
          </Button>
        </div>
      }
    >
      <p className="-mt-4 mb-6 text-muted">
        {t(
          "Choose what Niyeay writes for your own spellings, names and short forms. Voice typing uses the Khmer words too.",
        )}{" "}
        {t("Is a common word wrong?")}{" "}
        <button
          type="button"
          onClick={() => setIsReporting(true)}
          className="rounded-sm text-ink underline decoration-muted/50 underline-offset-3 transition-colors hover:decoration-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
        >
          {t("Report it")}
        </button>
      </p>
      <input
        ref={searchField}
        type="search"
        aria-label={t("Search your words")}
        placeholder={t("Search")}
        value={search}
        onChange={(event) => setSearch(event.target.value)}
        spellCheck={false}
        className="h-9 rounded-lg bg-page px-3 font-khmer outline-none ring-1 ring-line transition-shadow placeholder:text-muted focus:ring-2 focus:ring-accent"
      />
      {error && (
        <p role="alert" className="mt-4 text-danger">
          {message(error)}
        </p>
      )}
      <p role="status" className="mt-4 text-muted empty:hidden">
        {notice}
      </p>
      {words && words.length > 0 && (
        <ul aria-label={t("Your words")} className="mt-2">
          {words.map((word) => (
            <WordRow
              key={word.id}
              word={word}
              onEdit={() => setEdited(word)}
              onDelete={() => {
                // The button is gone after this, and the focus with it.
                searchField.current?.focus();
                void remove(word.id);
              }}
            />
          ))}
        </ul>
      )}
      {words?.length === 0 && (
        <p role="status" className="py-12 text-center text-muted">
          {isEmpty
            ? t("You have not added any words yet.")
            : t("No words match “{search}”.", { search })}
        </p>
      )}
      {edited && (
        <WordDialog
          word={edited === "new" ? null : edited}
          onSave={save}
          onClose={() => setEdited(null)}
        />
      )}
      {isReporting && <ReportDialog onClose={() => setIsReporting(false)} />}
    </Page>
  );
}
