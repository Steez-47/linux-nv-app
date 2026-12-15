<!-- Generic dual-fan board. Reuse one impeller so both fans share the same lighting. -->
<svg viewBox="0 0 436 236" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
  <defs>
    <linearGradient id="aluminum" x1="0" y1="0" x2=".68" y2="1">
      <stop stop-color="#e3eaed"/>
      <stop offset=".21" stop-color="#9fa7ac"/>
      <stop offset=".5" stop-color="#4f575f"/>
      <stop offset=".85" stop-color="#9da6ad"/>
      <stop offset="1" stop-color="#434c54"/>
    </linearGradient>
    <linearGradient id="shroud" x2=".6" y2="1">
      <stop stop-color="#414950"/>
      <stop offset=".35" stop-color="#242b31"/>
      <stop offset=".7" stop-color="#161c22"/>
      <stop offset="1" stop-color="#282f36"/>
    </linearGradient>
    <linearGradient id="blades" x1="0" y1=".3" x2="1" y2=".7">
      <stop stop-color="#6a737b"/>
      <stop offset=".17" stop-color="#383f48"/>
      <stop offset=".68" stop-color="#1a2028"/>
      <stop offset="1" stop-color="#0a0d11"/>
    </linearGradient>
    <radialGradient id="fan-shade" cx=".5" cy=".5" r=".5">
      <stop offset=".24" stop-color="#060a10" stop-opacity=".85"/>
      <stop offset=".56" stop-color="#060a10" stop-opacity="0"/>
      <stop offset=".9" stop-color="#060a10" stop-opacity=".25"/>
      <stop offset="1" stop-color="#060a10" stop-opacity=".95"/>
    </radialGradient>
    <pattern id="fins" width="4" height="6" patternUnits="userSpaceOnUse">
      <rect width="4" height="6" fill="#0d1116"/>
      <path d="M.5 0V6" stroke="#65707a" stroke-width=".85"/>
      <path d="M2 0V6" stroke="#313940" stroke-width=".8"/>
    </pattern>
    <pattern id="contacts" width="4" height="10" patternUnits="userSpaceOnUse">
      <rect width="4" height="10" fill="#5d4922"/>
      <rect width="3" height="10" fill="#dbb76d"/>
    </pattern>
    <path id="blade" d="M-10-13C-15-28-11-45 1-55Q15-56 27-48C8-45 0-32 1-15Z" fill="url(#blades)" stroke="#05090e" stroke-width="1.3"/>
    <g id="fan">
      <circle r="64" fill="#090c10" stroke="#7e888e" stroke-width="1.2"/>
      <circle r="60" fill="url(#fins)" stroke="url(#aluminum)" stroke-width="1.4"/>
      {#each Array(13) as _, i}
        <g transform="rotate({i * 360/13})">
          <use href="#blade"/>
          <path d="M-8-23Q-10-41 2-54" fill="none" stroke="#abb6bf" opacity=".45"/>
        </g>
      {/each}
      <circle r="58" fill="url(#fan-shade)" />
      <circle r="19" fill="#0b0d0f" stroke="#48505a" />
      <circle r="16" fill="url(#shroud)" stroke="url(#aluminum)" stroke-width="1.5"/>
      <path d="M-11 6-6-6H-1L3 3 7-6H11L6 6H1L-3-3-7 6Z" fill="currentColor"/>
    </g>
    <g id="screw">
      <circle r="2.6" fill="#080a0d" stroke="#848a8f" stroke-width=".7"/>
      <path d="M-1 0H1M0-1V1" stroke="#636b73" stroke-width=".7"/>
    </g>
  </defs>

  <g transform="matrix(1 -.14 0 .94 52 85)">
    <!-- Mounting bracket, heatsink, auxiliary power and edge connector. -->
    <path d="M0 8-34-21V109L-24 118V132L-17 138V124L0 139Z" fill="url(#aluminum)" stroke="#080b0e" />
    <path d="M-34-21-43-20-9 10 0 8Z" fill="#9da7ad"/>
    <g transform="matrix(1 .85 0 1 -31 -10)">
      {#each Array(13) as _, i}
        <path d="M1 {i*8}h7" stroke="#242b30" stroke-width="4"/>
      {/each}
      {#each Array(4) as _, i}
        <rect x="13" y={i*27} width="10" height="21" rx="2" fill="#0c1014" stroke="#c0cad1"/>
      {/each}
    </g>
    <g transform="matrix(1 0 1 .84 0 0)">
      <rect x="8" y="-34" width="341" height="40" rx="5" fill="#11161b" stroke="#667079" />
      <rect x="14" y="-30" width="329" height="32" rx="2" fill="url(#fins)" />
      <path d="M13-29H343M30-5H336" stroke="#969faa" />
      <rect x="64" y="-28" width="110" height="27" fill="#20272d" stroke="#55606a"/>
      <path d="M71-23H150L167-6H88Z" fill="#10151b"/>
      <path d="M82-15H154" stroke="currentColor" stroke-width="2.8"/>
      <rect x="236" y="-26" width="42" height="22" rx="2" fill="#080a0e" stroke="#7d8288"/>
      {#each Array(6) as _, i}
        <path d="M{241+i*6}-22v5m0 3v5" stroke="#333a40" stroke-width="4"/>
      {/each}
    </g>
    <path d="M40 138H71V154H40ZM76 138H217V154H76Z" fill="url(#contacts)" stroke="#191f24" stroke-width="2"/>
    <rect width="362" height="142" rx="12" fill="url(#shroud)" stroke="#090d11" stroke-width="4"/>
    <rect width="360" height="139" rx="10" fill="url(#fins)" stroke="url(#aluminum)" stroke-width="5"/>
    <path d="M6 9H120Q137 9 151 29L177 68 146 116Q136 131 119 131H6ZM354 9H240Q223 9 209 29L183 68 214 116Q224 131 241 131H354Z" fill="url(#shroud)"/>
    <g fill="none" stroke-linejoin="round">
      <path d="M62 4H122Q140 4 154 28L210 112Q224 135 241 135H298M62 135H122Q140 135 154 111L210 27Q224 4 241 4H298" stroke="#0c1218" stroke-width="12"/>
      <path d="M62 4H122Q140 4 154 28L210 112Q224 135 241 135H298M62 135H122Q140 135 154 111L210 27Q224 4 241 4H298" stroke="url(#aluminum)" stroke-width="7"/>
      <path d="M1 65V11Q1 1 11 1H347" stroke="#f2f5f5" opacity=".55" />
      <path d="M9 44V20L20 9H40M320 130H340L351 119V95" stroke="currentColor" stroke-width="2.4"/>
    </g>
    <use href="#fan" x="86" y="70"/>
    <use href="#fan" x="274" y="70"/>
    {#each [12,348] as x}
      <use href="#screw" {x} y="12"/>
      <use href="#screw" {x} y="127"/>
    {/each}
  </g>
</svg>

<style>
  svg { width: 100%; height: 100%; color: var(--accent); }
</style>
