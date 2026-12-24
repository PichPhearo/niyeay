import { useEffect, useState } from "react";
import { Button } from "../Button";

interface Props {
  disabled: boolean;
  getText: () => string;
}

export function CopyButton({ disabled, getText }: Props) {
  const [label, setLabel] = useState("Copy text");

  useEffect(() => {
    if (label === "Copy text") {
      return;
    }
    const timer = setTimeout(() => setLabel("Copy text"), 1500);
    return () => clearTimeout(timer);
  }, [label]);

  const copy = () => {
    navigator.clipboard.writeText(getText()).then(
      () => setLabel("Copied"),
      () => setLabel("Copying failed"),
    );
  };

  return (
    <Button disabled={disabled} onClick={copy}>
      <span aria-live="polite">{label}</span>
    </Button>
  );
}
