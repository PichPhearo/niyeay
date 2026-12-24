import { useState } from "react";
import { Button } from "../Button";
import { useTexts } from "../language/LanguageProvider";
import { IconButton } from "./IconButton";
import type { OwnWord } from "./useOwnWords";

interface Props {
  word: OwnWord;
  onEdit: () => void;
  onDelete: () => void;
}

/** One word of the list. Deleting asks once more. */
export function WordRow({ word, onEdit, onDelete }: Props) {
  const { t } = useTexts();
  const [isDeleting, setIsDeleting] = useState(false);
  const [first, ...others] = word.khmer;

  return (
    <li className="flex min-h-14 items-center gap-4 border-b border-line py-1.5 last:border-b-0">
      <span className="w-2/5 max-w-48 shrink-0 break-words font-medium">{word.latin}</span>
      <span lang="km" className="min-w-0 flex-1 break-words font-khmer text-lg leading-8">
        {first}
        {others.map((text) => (
          <span key={text} className="text-muted">
            <span aria-hidden="true"> · </span>
            {text}
          </span>
        ))}
      </span>
      <span className="flex shrink-0 gap-1">
        {isDeleting ? (
          <>
            <Button autoFocus onClick={() => setIsDeleting(false)}>
              {t("Keep")}
            </Button>
            <Button isMain aria-label={t("Delete {word}", { word: word.latin })} onClick={onDelete}>
              {t("Delete")}
            </Button>
          </>
        ) : (
          <>
            <IconButton label={t("Edit {word}", { word: word.latin })} onClick={onEdit}>
              <path d="m3 13 .75-3L10.5 3.25l2.25 2.25L6 12.25 3 13ZM9 4.75 11.25 7" />
            </IconButton>
            <IconButton label={t("Delete {word}", { word: word.latin })} onClick={() => setIsDeleting(true)}>
              <path d="M3 4.5h10M6.25 4.5V3h3.5v1.5M4.5 4.5 5 13h6l.5-8.5M6.75 7v3.5M9.25 7v3.5" />
            </IconButton>
          </>
        )}
      </span>
    </li>
  );
}
