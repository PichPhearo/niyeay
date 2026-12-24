export interface Notice {
  title: string;
  paragraphs: string[];
}

/**
 * Reads the simple Markdown of `THIRD_PARTY_NOTICES.md`: one section with a
 * heading for each work, with quotes, links and code. The page shows plain text.
 */
export function noticesFrom(markdown: string): Notice[] {
  const [, ...sections] = markdown.replace(/\r/g, "").split(/^## /m);
  return sections.map((section) => {
    const [title = "", ...lines] = section.split("\n");
    const text = lines
      .map((line) => line.replace(/^> ?/, ""))
      .join("\n")
      .replace(/`([^`]+)`/g, "$1")
      .replace(/\[([^\]]+)\]\(([^)]+)\)/g, "$1 ($2)");
    const paragraphs = text
      .split(/\n\s*\n/)
      .map((paragraph) => paragraph.replace(/\s+/g, " ").trim())
      .filter((paragraph) => paragraph !== "");
    return { title: title.trim(), paragraphs };
  });
}
