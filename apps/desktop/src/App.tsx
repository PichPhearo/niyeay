import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import type { KeyboardEvent } from "react";
import { useUpdate } from "./home/useUpdate";
import { useTexts } from "./language/LanguageProvider";
import { usePreferences } from "./preferences/usePreferences";
import { IS_MAC } from "./system";
import { SUGGESTIONS_ID, SuggestionPanel, optionId } from "./typing/SuggestionPanel";
import { useTyping } from "./typing/useTyping";
import { VoiceButton } from "./voice/VoiceButton";
import { VoiceWave } from "./voice/VoiceWave";
import { useTalkKey } from "./voice/useTalkKey";
import { useVoice } from "./voice/useVoice";
import type { TalkRequest } from "./voice/useVoice";
import { BoxHeader } from "./window/BoxHeader";
import { FloatingIcon } from "./window/FloatingIcon";
import { IconMenu } from "./window/IconMenu";
import { InsertButton } from "./window/InsertButton";
import { useInsertion } from "./window/useInsertion";
import { useSelectedText } from "./window/useSelectedText";
import { useSelectionResult } from "./window/useSelectionResult";
import { useWindowForm } from "./window/useWindowForm";

/** The floating icon and its typing box. */
export default function App() {
  const { t, message } = useTexts();
  const { preferences } = usePreferences();
  const { update } = useUpdate();
  const newVersion = update?.version ?? null;
  const typing = useTyping(preferences?.khmerNumbers ?? false);
  const { textarea, panel, choose, finish, clear } = typing;
  const isOpen = panel.suggestions.length > 0;

  const { form, corner, isShrinking, run, moveIcon, error: formError } = useWindowForm();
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
  const voice = useVoice(
    useCallback((text) => void addSpoken.current(text), []),
    preferences?.sounds ?? true,
  );
  const { cancel: cancelVoice, onTalkKey } = voice;
  /** The user holds the talk shortcut while speaking. */
  const [isHeld, setIsHeld] = useState(false);
  useTalkKey(
    useCallback(
      (request: TalkRequest) => {
        setMenuOver(null);
        if (request !== "stop") {
          setIsHeld(request === "start");
        }
        onTalkKey(request);
      },
      [onTalkKey],
    ),
  );
  const isRecording = voice.stage === "recording";
  const isVoiceBusy = voice.stage === "starting" || voice.stage === "writing";
  const isWaveShown = isRecording || voice.stage === "writing";
  useEffect(() => {
    if (!isBoxShown) {
      cancelVoice();
    }
  }, [isBoxShown, cancelVoice]);
  const isInserting = useRef(false);
  const [hasDelivered, setHasDelivered] = useState(false);
  const selection = useSelectionResult();
  const { isWaiting: hasSelectedText } = useSelectedText(isBoxShown, (parts) => void typing.show(parts));
  useEffect(() => {
    // A menu would stay in front of the text.
    if (hasSelectedText) {
      setMenuOver(null);
    }
  }, [hasSelectedText]);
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
  /** Opens the main window from the menu of the icon. */
  const openHome = (command: "open_home" | "open_report") => {
    run(command);
    if (menuOver === "icon") {
      // At once, because the box was never shown. This ends the menu too.
      run("show_icon");
    } else {
      setMenuOver(null);
    }
  };
  const problem = typing.error ?? voice.error ?? formError ?? insertion.error;
  const target = insertion.target === "" ? t("the other app") : insertion.target;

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
        setHasDelivered(true);
        run("close_box");
      }
    } finally {
      isInserting.current = false;
    }
  };

  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    const isHeld = IS_MAC ? event.metaKey && !event.ctrlKey : event.ctrlKey;
    if (event.key === "Enter" && isHeld && !event.altKey && !event.shiftKey) {
      event.preventDefault();
      void insertText();
    } else if (event.key === "Escape" && !isOpen && !event.nativeEvent.isComposing) {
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
    ? isHeld
      ? t("Listening… Let go to write")
      : t("Listening… Esc cancels")
    : voice.stage === "starting"
      ? t("Wait for the microphone…")
      : voice.stage === "writing"
        ? t("Writing…")
        : null;
  const alert = problem && (
    <p role="alert" className="text-danger">
      {message(problem)}
    </p>
  );
  // The box grows out of the middle of the icon and shrinks into it. That
  // point is 30 pixels outside the box: a gap of 10 and half of the icon.
  const iconCenter = `${corner.right ? "calc(100% - 20px)" : "20px"} ${
    corner.bottom ? "calc(100% + 30px)" : "-30px"
  }`;

  if (form === null) {
    return null;
  }

  return (
    <>
      <FloatingIcon
        isOpen={isBoxShown}
        corner={corner}
        hasText={typing.hasText}
        hasUpdate={newVersion !== null && !update?.isPostponed}
        motion={selection.motion ?? (isIcon && hasDelivered ? "delivered" : null)}
        onMotionEnd={() => {
          selection.clear();
          setHasDelivered(false);
        }}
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
        newVersion={newVersion}
        onOpen={() => openHome("open_home")}
        onReport={() => openHome("open_report")}
        onHide={() => run("hide_window")}
        onClose={closeMenu}
      />
      {/* Only invisible while Niyeay is an icon, so that the text and its undo history stay. */}
      <main
        onKeyDownCapture={onKeyDownCapture}
        style={{ transformOrigin: iconCenter }}
        className={`fixed inset-x-2.5 flex h-55 flex-col overflow-hidden rounded-2xl bg-surface text-ink shadow-floating motion-reduce:transition-none ${
          corner.bottom ? "top-2.5" : "bottom-2.5"
        } ${
          isBoxShown
            ? "transition-[scale,opacity] duration-220 ease-grow"
            : "invisible scale-[0.2] opacity-0 transition-[scale,opacity,visibility] duration-180 ease-shrink"
        }`}
      >
        <BoxHeader
          title={voiceStatus ?? (target === null ? "Niyeay" : t("To: {app}", { app: target }))}
          onDrag={() => run("drag_box")}
          onClose={() => run("close_box")}
        />
        <div className="flex min-h-0 flex-1 items-start">
          <textarea
            ref={textarea}
            autoFocus
            spellCheck={false}
            autoCorrect="off"
            autoCapitalize="off"
            autoComplete="off"
            aria-label={t("Text")}
            aria-autocomplete="list"
            aria-controls={isOpen ? SUGGESTIONS_ID : undefined}
            aria-activedescendant={isOpen ? optionId(panel.selected) : undefined}
            placeholder={t("Type here, like knhom")}
            onInput={typing.onInput}
            onKeyDown={onKeyDown}
            onSelect={typing.onSelect}
            onClick={typing.onClick}
            className="h-full min-w-0 flex-1 resize-none bg-transparent px-3 py-0.5 font-khmer text-xl leading-8 caret-accent outline-none placeholder:text-muted"
          />
          <div className="flex shrink-0 gap-1 py-0.5 pr-2 empty:hidden">
            {voice.isAvailable && (
              <VoiceButton
                isRecording={isRecording}
                isBusy={isVoiceBusy}
                shortcut={preferences?.talkShortcut}
                onStart={() => {
                  setIsHeld(false);
                  void voice.start();
                }}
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
        {/* With nothing to show, the text gets this space. */}
        {(isOpen || isWaveShown || alert) && (
          <section
            className={`shrink-0 border-t border-line p-1.5 ${isOpen ? "h-28" : ""}`}
          >
            {isOpen ? (
              <SuggestionPanel
                suggestions={panel.suggestions}
                selected={panel.selected}
                onChoose={choose}
              />
            ) : isWaveShown ? (
              <VoiceWave loudness={voice.loudness} isWriting={!isRecording} />
            ) : (
              <div className="px-1.5 py-1 text-[13px]">{alert}</div>
            )}
          </section>
        )}
      </main>
    </>
  );
}
