import { useRef, useState } from "react";
import { Button } from "../Button";
import { Page } from "./Page";
import { WordDialog } from "./WordDialog";
import { WordRow } from "./WordRow";
import { useOwnWords } from "./useOwnWords";
import type { OwnWord } from "./useOwnWords";

export function MyWordsPage() {
  const searchField = useRef<HTMLInputElement>(null);
  const [search, setSearch] = useState("");
  const { words, error, notice, save, remove, exportAll, importFile } = useOwnWords(search);
  /** The word in the dialog, "new" for another one, or `null` when it is closed. */
  const [edited, setEdited] = useState<OwnWord | "new" | null>(null);
  const isEmpty = words?.length === 0 && search === "";

  return (
    <Page
      title="My Words"
      action={
        <div className="flex gap-2">
          <Button onClick={() => void importFile()}>Import</Button>
          <Button disabled={isEmpty} onClick={() => void exportAll()}>
            Export
          </Button>
          <Button isMain onClick={() => setEdited("new")}>
            Add word
          </Button>
        </div>
      }
    >
      <p className="-mt-4 mb-6 text-muted">
        Choose what Niyeay writes for your own spellings, names and short forms.
      </p>
      <input
        ref={searchField}
        type="search"
        aria-label="Search your words"
        placeholder="Search"
        value={search}
        onChange={(event) => setSearch(event.target.value)}
        spellCheck={false}
        className="h-9 rounded-lg bg-page px-3 font-khmer outline-none ring-1 ring-line transition-shadow placeholder:text-muted focus:ring-2 focus:ring-accent"
      />
      {error && (
        <p role="alert" className="mt-4 text-danger">
          {error}
        </p>
      )}
      <p role="status" className="mt-4 text-muted empty:hidden">
        {notice}
      </p>
      {words && words.length > 0 && (
        <ul aria-label="Your words" className="mt-2">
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
          {isEmpty ? "You have not added any words yet." : `No words match “${search}”.`}
        </p>
      )}
      {edited && (
        <WordDialog
          word={edited === "new" ? null : edited}
          onSave={save}
          onClose={() => setEdited(null)}
        />
      )}
    </Page>
  );
}
