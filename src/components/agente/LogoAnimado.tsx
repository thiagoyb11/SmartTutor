// Logo de SmartTutor (src/assets/logo.svg) animado para la pantalla de carga:
// el birrete cae y se apoya sobre el globo, y en el globo "escribe" el tutor.
export function LogoAnimado({ size = 140 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="56 56 400 400" fill="none" role="img" aria-label="SmartTutor"
      className="logo-animado">
      <g className="logo-globo">
        <path d="M170 215H342C371 215 394 238 394 267V319C394 348 371 371 342 371H223L165 408V371C138 368 118 346 118 319V267C118 238 141 215 170 215Z" fill="#93C5FD" />
        {[216, 256, 296].map((x, i) => (
          <circle key={x} className="logo-punto" style={{ animationDelay: `${1 + i * 0.18}s` }} cx={x} cy={318} r={13} fill="#fff" />
        ))}
      </g>
      <g className="logo-birrete">
        <path d="M160 185H352V247C330 266 295 276 256 276C217 276 182 266 160 247V185Z" fill="#1D4ED8" />
        <g className="logo-borla">
          <path d="M420 180V249" strokeWidth="12" strokeLinecap="round" strokeLinejoin="round" stroke="#1D4ED8" />
          <path d="M420 241C425 241 429 245 430 250L436 277H404L410 250C411 245 415 241 420 241Z" fill="#1D4ED8" />
        </g>
        <path d="M256 104L442 174L256 244L70 174L256 104Z" fill="#2563EB" />
      </g>
    </svg>
  );
}
