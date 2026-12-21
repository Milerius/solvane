export default `
<aside id="map" aria-labelledby="map-title" role="region">
 <div class="panel-heading">
  <span class="atlas-heading">Cartographic Atlas</span><h2 id="map-title"></h2> <div id="map-tabs" role="group" aria-label="Map view" hidden>
  <button id="local-tab" aria-controls="island-map" aria-pressed="true">Local Map</button>
  <button id="atlas-tab" aria-controls="map-spread" aria-pressed="false">World Atlas</button>
 </div>
 <button id="close" data-label="close">×</button>
 </div>
 <div id="chart-layers" role="group" aria-label="Map layers"></div>
 <div id="atlas-layout">
 <div id="chart-stage" tabindex="0" role="group" aria-label="Drag or use arrows to pan. Plus or minus to zoom. Click or press Enter to set a waypoint.">
 <section id="island-map" aria-label="Dawnbreak Isle" hidden>
  <svg id="island-chart" viewBox="0 0 1680 1480" role="img" aria-label="Dawnbreak Isle districts, hero and objective">
   <use href="#isle-art"/>
   <use href="#isle-details"/>
   <use id="local-player" href="#player"/>
   <g id="isle-pack-pin" visibility="hidden" pointer-events="none">
    <circle r="49" fill="#6a142dcc" stroke="#ffce78" stroke-width="7"/>
    <path d="M0 -34 12 -11 34 0 12 11 0 34 -12 11 -34 0 -12 -11Z" fill="#ffdf91"/>
   </g>
  </svg>
 </section>
 <svg id="shrine-chart" viewBox="930 30 660 570" hidden aria-label="Guild Shrine">
  <use href="#room"/><use href="#player" id="shrine-player"/>
  <g id="shrine-goal" visibility="hidden" pointer-events="none">
   <circle r="34" fill="#6a142dcc" stroke="#ffce78" stroke-width="5"/>
   <path d="M0 -25 9 -9 25 0 9 9 0 25 -9 9 -25 0 -9 -9Z" fill="#ffdf91"/>
  </g>
 </svg>
 <div id="map-spread" hidden>
  <svg id="diamond" viewBox="-130 -145 1940 1330" aria-hidden="true">
   <path d="M-26 490 840 -54 1706 490 840 1034Z" fill="#06151c" stroke="url(#brass)" stroke-width="9"/>
   <path d="M-66 490 840 -85 1746 490 840 1065Z" stroke="#53d8c4" stroke-dasharray="3 23" stroke-width="6"/>
   <use href="#cartography" transform="matrix(.51 .32 -.58 .362 841 -48)"/>
   <use id="atlas-player" href="#player" transform="matrix(.51 .32 -.58 .362 841 -48)"/>
   <g stroke="#e8c26b" stroke-width="5">
    <path d="M420 211H633L741 285M175 705H385L464 611M1516 727H1194L1112 658"/>
    <g fill="#f4f1e6" stroke="#06141d" stroke-width="16" paint-order="stroke" font-family="Georgia,serif" font-size="66" text-anchor="middle">
     <text x="482" y="185" data-key="region_aethelwood"/>
     <text x="258" y="680" data-key="region_valdoria"/>
     <text x="1396" y="702" data-key="region_solmere"/>
    </g>
   </g>
   <path d="M840 -116l40 56-40 56-40-56ZM840 985l40 56-40 56-40-56Z" fill="url(#ice)" stroke="url(#gilt)" stroke-width="7"/>
   <g id="atlas-pack-pin" visibility="hidden" pointer-events="none">
    <circle r="49" fill="#6a142dcc" stroke="#ffce78" stroke-width="7"/>
    <path d="M0 -34 12 -11 34 0 12 11 0 34 -12 11 -34 0 -12 -11Z" fill="#ffdf91"/>
   </g>
  </svg>
 </div>
  <svg id="chart-overlay" aria-hidden="true">
   <defs>
    <pattern id="territory-hatch" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(37)">
     <rect width="7" height="7" fill="#9c0b2638"/><path d="M1 0V7" stroke="#ff6d8891" stroke-width="2"/>
    </pattern>
   </defs>
   <g id="territories"></g>
   <path id="quest-trail" fill="none" stroke="#ffdc72" stroke-dasharray="4 7" stroke-width="2"/>
  </svg>
  <div id="chart-marks"></div>
  <div id="chart-hero" hidden aria-hidden="true"></div>
  <div id="chart-rose" aria-hidden="true"></div>
  <div class="chart-control">
   <button id="chart-out" aria-label="Zoom out">−</button>
   <button id="chart-reset" title="Reset map">100%</button>
   <button id="chart-in" aria-label="Zoom in">+</button>
  </div>
  <div id="poi-card" class="poi-card" role="group" aria-label="Place details" hidden></div>
 </div>
 <aside id="chart-index">
  <div id="districts">
   <div id="local-goal" aria-live="polite"></div>
   <div id="district-list"></div>
   <p id="district-detail"></p>
   <div id="isle-legend"><span>● Resident</span><span>◆ Workshop</span><span>• Harvest</span><span>! Quest</span><span>⚓ Pier</span></div>
  </div>
  <section id="routes">
   <h3 data-key="waystone_travel_title"></h3>
   <div id="row0" data-region="0"><span data-key="region_valdoria"></span><small id="status0"></small><button hidden id="warp0" data-key="warp"></button></div>
   <div id="row1" data-region="1"><span data-key="region_solmere"></span><small id="status1"></small><button hidden id="warp1" data-key="warp"></button></div>
   <div id="row2" data-region="2"><span data-key="region_aethelwood"></span><small id="status2"></small><button hidden id="warp2" data-key="warp"></button></div>
   <div class="ferry"><span data-key="skiff_title"></span><small id="phase"></small></div>
   <button id="dawnbreak-route" aria-label="Return to Dawnbreak Isle">◇ Dawnbreak Isle · Sky Sanctuary</button>
  </section>
  <section id="frontier" aria-label="Charted islands"></section>
  <p id="shrine-index" hidden>Guild Shrine · Inspect the map, then leave by the southern doorway.</p>
 </aside>
 </div>
 <div id="chart-readout">
  <button id="chart-objective" title="Locate tracked quest" hidden></button>
  <span id="chart-distance" role="status">Click the chart to mark a waypoint</span>
  <button id="chart-clear" hidden>Clear pin</button>
 </div>
</aside>
<section class="plate" id="atlas">
   <button id="regions" data-label="regions_title" aria-controls="map" aria-expanded="false">
    <svg viewBox="0 0 24 24"><path d="M2 5l7-3 6 3 7-3v17l-7 3-6-3-7 3zM9 2v17m6-14v17"/></svg><span id="radar-label">Atlas</span><kbd>M</kbd>
   </button>
 <button id="map-view" data-label="continent_map" aria-controls="map">
 <svg id="compass-dial" viewBox="0 0 260 260" aria-hidden="true">
  <defs>
   <clipPath id="radar-cut"><path d="M86 24H174L236 86V174L174 236H86L24 174V86Z"/></clipPath>
   <linearGradient id="dial-metal" x1="0" y1="0" x2=".85" y2="1">
    <stop stop-color="#fff5c2"/><stop offset=".25" stop-color="#bf8741"/>
    <stop offset=".51" stop-color="#ffecae"/><stop offset=".72" stop-color="#a6672a"/><stop offset="1" stop-color="#ffe4a0"/>
   </linearGradient>
   <linearGradient id="facing-glow" x1="0" y1="1" x2="0" y2="0">
    <stop stop-color="#fffde7" stop-opacity=".85"/><stop offset="1" stop-color="#e4fff8" stop-opacity=".06"/>
   </linearGradient>
  </defs>
  <g clip-path="url(#radar-cut)">
  <rect x="22" y="22" width="216" height="216" fill="#0b2934"/>
 <svg id="minimap" x="24" y="24" viewBox="0 0 1680 1480" width="212" height="212" aria-hidden="true">
  <defs>
   <radialGradient id="ocean"><stop stop-color="#155364"/><stop offset="1" stop-color="#081b29"/></radialGradient>
   <pattern id="grid" width="168" height="168" patternUnits="userSpaceOnUse"><path d="M168 0H0V168" stroke="#6ad9e438" stroke-width="8"/></pattern>
   <path id="lands" d="M182 219Q271 79 478 150L589 194Q686 236 662 370L619 486 538 569 426 608 306 568 171 454 147 338Z M293 922L380 873 510 857 609 900 734 874 795 979 770 1106 717 1218 533 1212 365 1231 279 1148Z M998 988L1098 917 1180 931 1188 1127 1143 1260 1046 1231 978 1107Z M1244 934L1324 881 1440 905 1539 984 1508 1199 1370 1260 1320 1168 1359 1044Z"/>
   <path id="bridges" d="M488 567V903M753 1093H1007M1160 1093H1373M595 477H706M1140 936V859"/>
  </defs>
  <g id="continent-radar">
  <g id="cartography">
  <rect x="12" y="12" width="1656" height="1456" rx="131" fill="url(#ocean)" stroke="#6a9c97" stroke-width="12"/>
  <rect width="1680" height="1480" fill="url(#grid)" stroke="none"/>
  <use href="#lands" stroke="#10847f" stroke-width="76"/>
  <use href="#lands" stroke="#93f3d9" stroke-width="42"/>
  <use href="#lands" fill="#2b766c" stroke="#50d2b5" stroke-width="12"/>
  <path d="M209 260Q311 112 499 217L565 270 433 306 371 493 242 441ZM1023 1052L1116 970 1153 1151 1084 1186ZM1310 954L1452 965 1492 1136 1392 1194 1405 1045Z" fill="#56997e" stroke="none"/>
  <path d="M253 367l77-122 63 119-37-23-23 23-39-29ZM611 1024l65-107 53 89-50-19Z" fill="#ede8b7" stroke="#937748" stroke-width="10"/>
  <path d="M528 311q-74 36-35 93t92-1q48-90-57-92M479 1129q42-64 91 0t-91 0" fill="#70b5b1" stroke="#efe7bd" stroke-width="13"/>
  <use href="#bridges" stroke="#815f3b" stroke-width="55"/>
  <use href="#bridges" stroke="#f7cf82" stroke-width="29" stroke-dasharray="14 26"/>
  <path d="M731 485Q772 796 1140 814" stroke="#9ff5ec" stroke-width="13" stroke-dasharray="20 38"/>
  <g stroke="#865d26" stroke-width="11" transform="translate(1440 240)">
   <circle r="86"/><path fill="#fffce1" d="M0-137L36-27 119 0 29 27 0 125-27 29-119 0-30-26Z"/>
   <path fill="#916439" d="M0-134L33-23 0 0Z M-108 0H0L-26 26Z M0 0V119L-28 25Z M0 0L25 25 113 0Z"/>
  </g>
  <g id="room" visibility="hidden">
   <rect x="968" y="69" width="584" height="463" rx="35" stroke="#896139" stroke-width="22" fill="#23566a"/>
   <path d="M1184 103h152v52h-152ZM1198 260h124v92h-124Z" fill="#b16840" stroke="#624323" stroke-width="12"/>
   <path d="M1202 526H1318" stroke="#fffacc" stroke-width="40"/>
  </g>
  <g stroke-width="19"><circle id="stone0" r="37"/><circle id="stone1" r="37"/><circle id="stone2" r="37"/></g>
  <g id="boat" stroke="#63321c" stroke-width="14"><path fill="#f38a32" d="M0-80Q64-34 40 54L0 71-40 54Q-64-34 0-80Z"/><path d="M0-28V33" stroke="#fff6d8"/></g>

  </g>
  <g id="region-labels" stroke="#03141d" stroke-width="26" paint-order="stroke" fill="#fffbed" font-family="Georgia,serif" font-size="111" text-anchor="middle" font-weight="bold">
   <text x="452" y="540" data-key="region_aethelwood"/>
   <text x="514" y="1362" data-key="region_valdoria"/>
   <text x="1257" y="1362" data-key="region_solmere"/>
  </g>
  </g>
  <g id="isle-radar">
   <g id="isle-art">
    <rect width="1680" height="1480" fill="url(#ocean)"/>
    <rect width="1680" height="1480" fill="url(#grid)"/>
    <g id="isle-terrain" shape-rendering="crispEdges"></g>
   </g>
   <defs><g id="isle-details">
    <g id="isle-sites"></g>
    <g id="district-pins"></g>
    <g id="isle-quests"></g>
    <g id="quest-beacon" visibility="hidden">
     <circle r="49" fill="#25f5d733" stroke="#75fff0" stroke-width="7"/>
     <path d="M0-45V0" stroke="#75fff0" stroke-width="6"/>
     <path d="M0-111L24-79 0-47 -24-79Z" fill="#45ffeb" stroke="#fff9d6" stroke-width="6"/>
    </g>
   </g></defs>
  </g>
  <defs><g id="player"><circle r="73" fill="#fff8d5" stroke="#195047" stroke-width="10"/><path d="M0-90L54 44 0 24-54 44Z" fill="#107772" stroke="#093938" stroke-width="13"/></g>
  </defs>
 </svg>
  <g id="radar-pips"></g>
  <g id="radar-hero" transform="translate(130 130)">
   <path d="M0 0L-29 -47Q0 -61 29 -47Z" fill="url(#facing-glow)" stroke="#fffcbd66"/>
   <path d="M0 -13L9 9 0 5 -9 9Z" stroke="#052731" stroke-width="2.3" fill="#fffdf3"/>
  </g>
  <g id="radar-waypoint" visibility="hidden"></g>
  <g id="radar-goal" visibility="hidden"></g>
  </g>
  <g id="radar-rim"></g>
 </svg>
 </button>
 <div id="compass-bar" class="row">
  <button id="radar-out" aria-label="Minimap zoom out">−</button>
  <button id="radar-layers" aria-label="Quick map filters" aria-expanded="false" aria-controls="radar-filters"></button>
  <button id="radar-in" aria-label="Minimap zoom in">+</button>
 </div>
 <div id="radar-filters" role="group" aria-label="Minimap layers" hidden></div>
 <button id="radar-bearing" aria-label="Locate tracked quest" hidden></button>
  <div class="row" id="camera">
   <button id="left" data-label="cam_rotate_left">Q</button>
   <button id="right" data-label="cam_rotate_right">E</button>
   <button id="reset" data-label="cam_reset"><span data-key="reset_view"></span></button>
   <button id="plus" data-label="cam_zoom_in">+</button>
   <button id="minus" data-label="cam_zoom_out">−</button>
  </div>
</section>
`;
