import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import type { KeyboardEvent } from "react";
import { Button } from "./Button";
import { CopyButton } from "./typing/CopyButton";
import { DictionaryStatus } from "./typing/DictionaryStatus";
import { KeyHelp } from "./typing/KeyHelp";
import { usePreferences } from "./preferences/usePreferences";
import { SUGGESTIONS_ID, SuggestionPanel, optionId } from "./typing/SuggestionPanel";
import { useTyping } from "./typing/useTyping";
import { VoiceButton } from "./voice/VoiceButton";
import { VoiceWave } from "./voice/VoiceWave";
import { useVoice } from "./voice/useVoice";
import { BoxHeader } from "./window/BoxHeader";
import { FloatingIcon } from "./window/FloatingIcon";
import { IconMenu } from "./window/IconMenu";
import { InsertButton } from "./window/InsertButton";
import { useInsertion } from "./window/useInsertion";
import { useWindowForm } from "./window/useWindowForm";

export default function App() {
  const typing = useTyping();
  const { textarea, panel, choose, finish, clear } = typing;
  const isOpen = panel.suggestions.length > 0;

  const { form, corner, isShrinking, run, moveIcon, error: formError } = useWindowForm();
  const isFull = form === "full";
  const isBox = form === "box";
  const isIcon = form === "icon";
  // The menu needs the space and the focus of the box, so the window becomes a
  // box for it. This is what the menu was opened over.
  const [menuOver, setMenuOver] = useState<"icon" | "box" | null>(null);
  const isMenuShown = isBox && !isShrinking && menuOver !== null;
  const isBoxShown = isBox && !isShrinking && menuOver !== "icon";
  const focusText = useCallback(() => textarea.current?.focus(), [textarea]);
  // The text was hidden while Niyeay was an icon, so it lost the focus.
  useLayoutEffect(focusText, [focusText, form, isBoxShown]);
  const insertion = useInsertion(focusText);
  // The text may still change while the user speaks, so this always uses the
  // newest version.
  const addSpoken = useRef(typing.addSpoken);
  addSpoken.current = typing.addSpoken;
  const { preferences } = usePreferences();
  const voice = useVoice(
    useCallback((text) => void addSpoken.current(text), []),
    preferences?.sounds ?? true,
  );
  const { cancel: cancelVoice } = voice;
  const isRecording = voice.stage === "recording";
  const isVoiceBusy = voice.stage === "starting" || voice.stage === "writing";
  const isWaveShown = isRecording || voice.stage === "writing";
  const isTextShown = isFull || isBoxShown;
  useEffect(() => {
    if (!isTextShown) {
      cancelVoice();
    }
  }, [isTextShown, cancelVoice]);
  const isInserting = useRef(false);
  const [hasDelivered, setHasDelivered] = useState(false);
  useEffect(() => {
    if (isBox) {
      setHasDelivered(false);
    } else {
      setMenuOver(null);
    }
  }, [isBox]);

  const closeMenu = useCallback(() => {
    if (menuOver === "icon") {
      run("close_box");
    } else {
      setMenuOver(null);
      focusText();
    }
  }, [menuOver, run, focusText]);
  useEffect(() => {
    if (!isMenuShown) {
      return;
    }
    // Like every menu, it closes when the user goes to another program.
    const onBlur = () => {
      setTimeout(() => {
        if (!document.hasFocus()) {
          closeMenu();
        }
      });
    };
    window.addEventListener("blur", onBlur);
    return () => window.removeEventListener("blur", onBlur);
  }, [isMenuShown, closeMenu]);
  const problem = typing.error ?? voice.error ?? formError ?? insertion.error;
  const target = insertion.target === "" ? "the other app" : insertion.target;

  const insertText = async () => {
    if (isRecording) {
      // The user sees the text before it goes anywhere.
      void voice.finish();
      return;
    }
    if (isInserting.current || isVoiceBusy) {
      return;
    }
    isInserting.current = true;
    try {
      const text = await finish();
      if (text !== "" && (await insertion.insert(text))) {
        clear();
        if (isBox) {
          setHasDelivered(true);
          run("close_box");
        }
      }
    } finally {
      isInserting.current = false;
    }
  };

  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key === "Enter" && event.ctrlKey && !event.altKey && !event.shiftKey) {
      event.preventDefault();
      void insertText();
    } else if (event.key === "Escape" && isBox && !isOpen && !event.nativeEvent.isComposing) {
      event.preventDefault();
      run("close_box");
    } else {
      typing.onKeyDown(event);
    }
  };

  /** Before the text sees the key: Esc first ends a recording. */
  const onKeyDownCapture = (event: KeyboardEvent) => {
    if (event.key === "Escape" && (isRecording || voice.stage === "starting")) {
      event.preventDefault();
      event.stopPropagation();
      cancelVoice();
    }
  };

  const voiceStatus = isRecording
    ? "Listening… Esc cancels"
    : voice.stage === "writing"
      ? "Writing…"
      : null;
  const alert = problem && (
    <p role="alert" className="text-danger">
      {problem}
    </p>
  );
  // The box grows out of the middle of the icon and shrinks into it. That
  // point is 34 pixels outside the box: a gap of 10 and half of the icon.
  const iconCenter = `${corner.right ? "calc(100% - 24px)" : "24px"} ${
    corner.bottom ? "calc(100% + 34px)" : "-34px"
  }`;

  if (form === null) {
    return null;
  }

  return (
    <>
      <FloatingIcon
        isShown={!isFull}
        isOpen={isBoxShown}
        corner={corner}
        hasText={typing.hasText}
        hasDelivered={isIcon && hasDelivered}
        onToggle={() => {
          setMenuOver(null);
          run(isBoxShown ? "close_box" : "open_box");
        }}
        onDrag={moveIcon}
        onDrop={() => run("drop_icon")}
        onMenu={() => {
          setMenuOver(isBoxShown ? "box" : "icon");
          if (!isBoxShown) {
            run("open_box");
          }
        }}
        onApproach={() => run("remember_program")}
      />
      <IconMenu
        isShown={isMenuShown}
        corner={corner}
        onFullWindow={() => run("show_full_window")}
        onHide={() => run("hide_window")}
        onClose={closeMenu}
      />
      {/* Only invisible while Niyeay is an icon, so that the text and its undo history stay. */}
      <main
        data-form={isFull ? "full" : "box"}
        onKeyDownCapture={onKeyDownCapture}
        style={isFull ? undefined : { transformOrigin: iconCenter }}
        className={`flex flex-col text-ink motion-reduce:transition-none ${
          isFull
            ? `h-screen gap-3 bg-page p-4 transition-opacity duration-150 ${isShrinking ? "opacity-0" : "animate-fade"}`
            : `fixed inset-x-2.5 h-55 overflow-hidden rounded-2xl bg-surface shadow-floating ${
                corner.bottom ? "top-2.5" : "bottom-2.5"
              } ${
                isBoxShown
                  ? "transition-[scale,opacity] duration-220 ease-grow"
                  : "invisible scale-[0.2] opacity-0 transition-[scale,opacity,visibility] duration-180 ease-shrink"
              }`
        }`}
      >
        {!isFull && (
          <BoxHeader
            title={voiceStatus ?? (target === null ? "Niyeay" : `To: ${target}`)}
            onDrag={() => run("drag_box")}
            onFullWindow={() => run("show_full_window")}
            onClose={() => run("close_box")}
          />
        )}
        <div className="flex min-h-0 flex-1 items-end rounded-xl bg-surface ring-1 ring-line box:items-start box:rounded-none box:ring-0">
          <textarea
            ref={textarea}
            autoFocus
            spellCheck={false}
            autoComplete="off"
            aria-label="Text"
            aria-autocomplete="list"
            aria-controls={isOpen ? SUGGESTIONS_ID : undefined}
            aria-activedescendant={isOpen ? optionId(panel.selected) : undefined}
            placeholder={isFull ? "Type with Latin letters, like knhom" : "Type here, like knhom"}
            onInput={typing.onInput}
            onKeyDown={onKeyDown}
            onSelect={typing.onSelect}
            onClick={typing.onClick}
            className="h-full min-w-0 flex-1 resize-none bg-transparent px-5 py-4 font-khmer text-2xl leading-[1.9] caret-accent outline-none placeholder:text-muted box:px-3 box:py-0.5 box:text-xl box:leading-8"
          />
          <div className="flex shrink-0 gap-2 p-3 empty:hidden box:gap-1 box:py-0.5 box:pl-0 box:pr-2">
            {voice.isAvailable && (
              <VoiceButton
                isRecording={isRecording}
                isBusy={isVoiceBusy}
                onStart={() => void voice.start()}
                onFinish={() => void voice.finish()}
              />
            )}
            {target !== null && (
              <InsertButton
                target={target}
                disabled={!typing.hasText}
                onClick={() => void insertText()}
              />
            )}
          </div>
        </div>
        {/* With nothing to show, the box gives this space to the text. */}
        {(isFull || isOpen || isWaveShown || alert) && (
          <section
            className={`h-36 shrink-0 rounded-xl bg-surface p-2 ring-1 ring-line box:rounded-none box:border-t box:border-line box:p-1.5 box:ring-0 ${
              isOpen ? "box:h-28" : "box:h-auto"
            }`}
          >
            {isOpen ? (
              <SuggestionPanel
                suggestions={panel.suggestions}
                selected={panel.selected}
                onChoose={choose}
              />
            ) : isWaveShown ? (
              <VoiceWave loudness={voice.loudness} isWriting={!isRecording} />
            ) : isFull ? (
              <KeyHelp shortcut={insertion.shortcut} />
            ) : (
              <div className="px-1.5 py-1 text-[13px]">{alert}</div>
            )}
          </section>
        )}
        {isFull && (
          <footer className="flex shrink-0 items-center justify-between gap-4 pl-1 text-xs text-muted">
            {alert ||
              (voiceStatus !== null ? (
                <p role="status">{voiceStatus}</p>
              ) : target !== null ? (
                <p role="status" className="truncate">
                  Ctrl+Enter inserts into {target}
                </p>
              ) : (
                <DictionaryStatus />
              ))}
            <div className="flex shrink-0 gap-2">
              <Button onClick={() => run("close_box")}>Shrink to icon</Button>
              <CopyButton
                disabled={!typing.hasText}
                getText={() => textarea.current?.value ?? ""}
              />
            </div>
          </footer>
        )}
      </main>
    </>
  );
}
