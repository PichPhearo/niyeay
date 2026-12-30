import { NiyeaySymbol } from "../../window/NiyeaySymbol";
import { INK, Scene, Words } from "./ink";
import { AtDesk, Cat, Person, Sitting, Waving } from "./people";

/** Two people greet each other in both languages. */
export function LanguageScene() {
  return (
    <Scene>
      <g transform="translate(44 68)">
        <Person hair="bun" isTalking hasKrama />
      </g>
      <g transform="translate(528 68) scale(-1 1)">
        <Person hair="short" />
      </g>
      <path d="M164 24h92q18 0 18 18v36q0 18-18 18h-60l-24 20 4-20h-12q-18 0-18-18V42q0-18 18-18Z" />
      <Words x={210} y={72} size={32} isKhmer>
        សួស្ដី
      </Words>
      <path
        d="M304 104h76q18 0 18 18v28q0 18-18 18h-76q-18 0-18-18v-28q0-18 18-18Z M398 132l18 14-18 4"
        fill={INK}
      />
      <Words x={342} y={146} size={28} fill="white">
        Hello
      </Words>
    </Scene>
  );
}

/** He types Latin letters, and Khmer comes out. */
export function TypingScene() {
  return (
    <Scene>
      <g transform="translate(110 22)">
        <AtDesk />
      </g>
      <path d="M34 48h116q16 0 16 16v28q0 16-16 16H34q-16 0-16-16V64q0-16 16-16Z" />
      <Words x={92} y={88} size={28}>
        knhom
      </Words>
      <path d="M404 20h110q20 0 20 20v44q0 20-20 20h-74l-26 22 2-22h-12q-20 0-20-20V40q0-20 20-20Z" fill={INK} />
      <Words x={459} y={76} size={40} isKhmer fill="white">
        ខ្ញុំ
      </Words>
    </Scene>
  );
}

/** A switch in the system settings is on, and the cat likes it. */
export function PermissionScene() {
  return (
    <Scene>
      <g transform="translate(330 32) scale(0.95)">
        <Cat />
      </g>
      <path d="M112 102h336q22 0 22 22v48q0 22-22 22H112q-22 0-22-22v-48q0-22 22-22Z" />
      <g transform="translate(112 120)">
        <rect width="56" height="56" rx="15" fill={INK} />
        <svg x="9" y="9" width="38" height="38" stroke="none" className="text-white">
          <NiyeaySymbol className="size-full" />
        </svg>
      </g>
      <Words x={240} y={158} size={30}>
        Niyeay
      </Words>
      <rect x="370" y="126" width="78" height="44" rx="22" fill={INK} />
      <circle cx="426" cy="148" r="14" />
    </Scene>
  );
}

/** She sits on a message, which turns into Khmer. */
export function ConvertScene() {
  return (
    <Scene>
      <path d="M52 122h456q20 0 20 20v40q0 20-20 20H52q-20 0-20-20v-40q0-20 20-20Z" />
      <g transform="translate(42 7) scale(0.66)">
        <Sitting />
      </g>
      <rect x="194" y="142" width="142" height="40" rx="6" fill={INK} stroke="none" />
      <Words x={265} y={170} size={22} fill="white">
        tv psar
      </Words>
      <path d="M352 162h30M373 152l11 10-11 10" fill="none" />
      <Words x={450} y={173} size={28} isKhmer>
        ទៅផ្សារ
      </Words>
      <g transform="translate(384 55)">
        <Cat />
      </g>
    </Scene>
  );
}

/** She speaks, and her words are written down. */
export function SpeakingScene() {
  return (
    <Scene>
      <g transform="translate(66 68)">
        <Person hair="bob" isTalking />
      </g>
      {/* The sound of her voice, as in the logo */}
      <g strokeWidth="9">
        {[22, 46, 74, 52, 30].map((height, index) => (
          <path
            key={index}
            d={`M${206 + index * 20} ${128 - height / 2}v${height}`}
            style={{ animationDelay: `${index * -170}ms` }}
            className="animate-sound [transform-box:fill-box] origin-center motion-reduce:animate-none"
          />
        ))}
      </g>
      <path d="M330 78h176q20 0 20 20v60q0 20-20 20H330q-20 0-20-20V98q0-20 20-20Z" />
      <Words x={418} y={139} size={34} isKhmer>
        ខ្ញុំទៅផ្សារ
      </Words>
    </Scene>
  );
}

/** Somebody waves next to the icon of Niyeay. */
export function ReadyScene() {
  return (
    <Scene>
      <g transform="translate(160 68)">
        <Waving />
      </g>
      <g transform="translate(384 137)">
        <rect width="84" height="84" rx="22" fill={INK} />
        <svg x="14" y="14" width="56" height="56" stroke="none" className="text-white">
          <NiyeaySymbol className="size-full" />
        </svg>
        <g transform="translate(-14 -66) scale(0.95)">
          <Cat />
        </g>
      </g>
      <path d="M60 224h440" strokeWidth="8" />
    </Scene>
  );
}
