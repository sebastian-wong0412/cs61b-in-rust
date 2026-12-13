// A small print of the Campanile and the bay. Keep the same drawing at dusk.
const repeat = (n, draw) => Array.from({ length: n }, (_, i) => draw(i)).join("");
const use = (name, x, y, scale = 1) =>
  `<use href="#${name}" transform="translate(${x} ${y}) scale(${scale})"/>`;

function bridge() {
  const pier = (x) => `<path d="M${x} 218v-71m4 71v-71" stroke-width="2"/>
    ${repeat(5, i => `<path d="M${x} ${150+i*11}h4l-4 10h4"/>`)}`;
  return `<g stroke="var(--bridge)" fill="none" stroke-width=".9">
    <path d="M47 200L416 194" stroke-width="3"/>
    <path d="M52 198Q143 188 186 149Q261 225 336 149Q384 194 464 195" stroke-width="1.7"/>
    ${pier(184)}${pier(334)}
    ${repeat(17, i => {
      const t = (i+1)/18;
      return `<path d="M${186+t*150} ${149+152*t*(1-t)}V${197-t*2}"/>`;
    })}
    ${repeat(9, i => `<path d="M${96+10*i} ${193-i*i*.51}V198M${346+9*i} ${157+i*8-i*i*.47}V194"/>`)}
  </g>`;
}

function tower() {
  return `<g stroke="var(--etch)" stroke-width=".9" stroke-linejoin="round">
    <path d="M483 266L486 103H532L536 266Z" fill="var(--stone)"/>
    <path d="M517 262L515 103H532L536 262Z" fill="var(--shade)"/>
    <path d="M487 265L490 114H511L513 265M491 260L493 118H508L509 260" fill="none"/>
    <path d="M521 121L523 248M526 121L528 248M529 121L532 248" opacity=".6"/>
    ${repeat(5, i => `<path d="M498 ${151+i*19}v-5h4v5z" fill="var(--shade)"/>`)}
    <path d="M482 104H535L532 111H485Z" fill="var(--stone)"/>
    <path d="M483 106H534M486 113H532M486 139H532" fill="none"/>
    <path d="M486 103V74H531V103" fill="var(--stone)"/>
    <path d="M515 103V74H531V103" fill="var(--shade)"/>
    ${[489,497.5,506,517,524].map((x,i) =>
      `<path transform="translate(${x} 81) scale(${i > 2 ? .73 : 1} 1)" d="M0 19V5Q3 -4 6 5V19Z" fill="var(--ink)"/>`).join("")}
    <path d="M482 72H535L532 77H485Z" fill="var(--stone)"/>
    <path d="M486 72L509 23L531 72Z" fill="var(--roof)"/>
    <path d="M509 23L514 72H531Z" fill="var(--shade)"/>
    <path d="M509 26L493 72M509 26L502 72M509 24V16M484 71H532M491 62H526M496 51H521" fill="none"/>
    <path d="M484 72V62L487 56L490 62V72M511 72V62L514 56L517 62V72M527 72V62L530 56L533 62V72" fill="var(--stone)"/>
    <circle cx="509" cy="21" r="1.8" fill="var(--roof)"/>
    <circle cx="500" cy="126" r="9" fill="var(--clock)" stroke-width="2"/>
    <ellipse cx="523.5" cy="126" rx="5.3" ry="8.6" fill="var(--clock)"/>
    <path d="M495 123L500 126L504 121M521 123L524 126L526 121" stroke-width="1.4" fill="none"/>
    ${repeat(12,i => `<path d="M500 118v1.8" transform="rotate(${i*30} 500 126)"/>`)}
  </g>`;
}

function hall(x, y, scale) {
  return `<g transform="translate(${x} ${y}) scale(${scale})">
    <path d="M0 0H149V62H0Z" fill="var(--stone)"/>
    <path d="M0 1H149V6H0ZM125 4H149V57H125Z" fill="var(--shade)"/>
    <path d="M-5 0L14 -16H130L155 0Z" fill="var(--roof)"/>
    <path d="M125 0L130 -16L155 0Z" fill="var(--etch)"/>
    <path d="M-5 0H154M0 25H149M0 27H149" stroke="var(--etch)" fill="none"/>
    ${repeat(12,i => `<path d="M${6+i*12} 21V11q3 -6 6 0v10zm0 25V32h6v14z" fill="var(--ink)"/>`)}
    <path d="M33 5L73 -13L113 5V8H33Z" fill="var(--stone)" stroke="var(--etch)"/>
    <path d="M39 9H107V46H39Z" fill="var(--shade)"/>
    ${repeat(6,i => `<path d="M${41+i*12} 9h5v36h-5z" fill="var(--stone)"/>`)}
  </g>`;
}

export function campus() {
  // Seeded silhouettes keep the artwork still when a study block is checked.
  let seed = 61;
  const random = () => ((seed = seed * 16807 % 2147483647) / 2147483647);
  const grove = (x, y, n, scale) =>
    repeat(n, i => use("oak", x+i*scale*25, y+Math.floor(random()*18), (scale*(.48+random()*.77)).toFixed(2)));
  return `<svg class="campus" viewBox="0 0 700 320" preserveAspectRatio="xMaxYMax slice" aria-hidden="true">
    <defs>
      <linearGradient id="sky" x2="0" y2="1">
        <stop stop-color="var(--sky)"/><stop offset=".65" stop-color="var(--haze)"/>
      </linearGradient>
      <linearGradient id="sun" x2="0" y2="1">
        <stop stop-color="var(--sun)"/><stop offset="1" stop-color="var(--sun-low)"/>
      </linearGradient>
      <path id="oak" d="M-32 15q-7-8 2-13-4-9 5-9 2-10 10-8 0-9 10-7 7-7 12 0 10-4 14 4 10 0 8 8 12 1 8 10 8 7 0 16q-2 8-13 6-8 11-18 4-8 9-17 0-7 4-11-3-10 3-11-8Z"/>
      <path id="cypress" d="M0 0l-2-15-4-6 1-10-4-3 2-6-3-12 3-6-1-8 4-12-1-9 6-21 2 15 4 8-1 5 4 12-2 8 3 4-2 9 2 10-3 4 1 12-5 5-1 16Z"/>
      <path id="gull" d="M0 1q6 0 10 6 4-8 13-8-8 2-13 11Q6 4 0 1Z"/>
      <filter id="paper"><feTurbulence type="fractalNoise" baseFrequency=".72" numOctaves="3" stitchTiles="stitch"/></filter>
    </defs>
    <path fill="url(#sky)" d="M0 0H700V320H0Z"/>
    <circle cx="405" cy="125" r="84" fill="var(--sun)" opacity=".12"/>
    <circle cx="405" cy="125" r="70" fill="url(#sun)"/>
    <g fill="var(--cloud)">
      <path d="M147 110h170q-10-7-31-6-7-13-29-10-4-8-16-8-22-18-42 9-23-2-25 8Z"/>
      <path d="M246 118h121l-26-4H269ZM371 93h120l-18-3-19 1q-12-9-28-1ZM287 139h161l-46-3h-68ZM554 133h167v-34q-31-8-52 6-12-4-24 7-25-4-34 10Z"/>
    </g>
    <g fill="var(--birds)">${use("gull",287,64,.75)}${use("gull",321,52,.52)}${use("gull",310,82,.45)}</g>
    <path d="M0 166L150 146L181 153L205 150L232 157L246 154L267 160L300 156L345 170L374 167L423 178L492 159L558 166L622 135L700 121V228H0Z" fill="var(--ridge)"/>
    <path d="M0 200L136 175L175 172L239 183L286 189L340 184L386 188L436 179L455 181L539 151L551 156L590 141L639 154L700 127V224H0Z" fill="var(--hill)"/>
    <path d="M0 207H530V252H0Z" fill="var(--water)"/>
    <g stroke="var(--cloud)" stroke-linecap="round">${repeat(36, () => `<path d="M${Math.round(70+random()*340)} ${Math.round(209+random()*31)}h${Math.round(4+random()*38)}"/>`)}</g>
    ${bridge()}
    <path d="M0 239L122 222L183 231L251 237L320 225L374 222L456 196L543 194L632 179L700 153V320H0Z" fill="var(--distant)"/>
    <g fill="var(--distant)">${grove(360,221,26,.51)}${use("cypress",555,234,.63)}${use("cypress",577,240,.83)}</g>
    ${tower()}${hall(555,226,.79)}${hall(307,253,.58)}
    <g fill="var(--grove)">${grove(258,265,22,.85)}${use("cypress",423,265,.55)}${use("cypress",437,264,.71)}${use("cypress",604,286,1.15)}</g>
    ${hall(400,256,1.16)}
    <path d="M0 294Q100 244 206 265T389 302L480 317L558 273L700 247V320H0Z" fill="var(--grove)"/>
    <g fill="var(--forest)">${grove(147,301,12,1.05)}${grove(537,275,6,1.16)}${use("cypress",370,307,.96)}${use("cypress",391,311,.68)}${use("cypress",571,312,1.02)}</g>
    <g fill="var(--ink)" class="oak-canopy">
      <path d="M648 296Q675 191 656 132Q650 106 606 85L582 38L589 40L607 76L624 80L610 52L616 48L635 82L660 97L654 41L670 18L669 73L682 104L700 67V320H650ZM690 198Q660 168 628 165L612 154L615 149L635 158L671 163Z"/>
      ${grove(610,22,5,1.27)}${grove(583,-4,6,1.04)}${grove(647,65,5,.61)}${grove(607,136,5,.63)}
      ${grove(683,122,2,1.35)}
    </g>
    <g fill="var(--ink)">
      ${grove(620,283,4,1.5)}
      <path d="M143 320Q260 280 322 303Q384 276 457 309Q492 311 553 291T700 272V320Z"/>
      ${grove(274,326,8,.86)}${grove(510,318,10,1.03)}
    </g>
    <path fill="#fff" filter="url(#paper)" opacity=".105" d="M0 0H700V320H0Z"/>
  </svg>`;
}
