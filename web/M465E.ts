/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M465E Multi-tap Echo (DSP Modules Audit 2026-12-13, 2026|59, item 3.3; XTM.WBSps.ca#140; was ECH-4):
 * four echoes of a flow, each at its own time, level and place, the last fed back and darkened. For a promo, a music
 * show's vocal, a stinger. The DSP is this repo's rust/ (wbs-multi-tap-echo), the insert "M465E" of
 * Ward-Beck-Plugin-Core, run by the Audio Tap (/api/racks); its output flow is `<source>.Echoed`.
 *
 *   125 250 375 500   the red screen: the times the four taps play at, ms (SYNC: snapped to sixteenths); NO TAP without one
 *   TAP 1 … 4         each a column: TIME (1 … 2000 ms), LEVEL (−60 … 0 dB), PAN (L … R), its white key (on)
 *   FEEDBACK · DAMP · MIX   0 … 95 % of the longest tap fed back · 500 Hz … 20 kHz (each repeat darker) · dry … wet
 *   BPM               the red screen and its knob (40 … 240); the key under it takes the tempo of the BPM module
 *   SYNC              the white key: the taps snap to sixteenth notes at BPM
 *   the tape · IN     the masking tape of the REVERB rack; the red key, in / out
 *
 * Two modules wide: four taps of three knobs need the room (DSP audit: "one module = 1 unit wide unless the function
 * needs more"). Why a separate file: each module face has its own file. Used by: XTM src/views/reverb-view.ts.
 */

import type { InsertFace, Panel, PanelItem, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';
import { racks } from '../../src/audio/engine/racks';

/** The width of the panel (two modules), its centre, the four tap columns. */
const W = 2 * 55.49, C = W / 2, COLS = [14, 41, 68, 95];

/** One tap's column: TIME, LEVEL, PAN and its key. */
const tap = (k: number): PanelItem[] => {
  const x = COLS[k - 1];
  return [
    { kind: 'text', at: [x, 171], s: `TAP ${k}`, size: 2.4 },
    { kind: 'knob', key: `tap${k}_ms`, cap: 'orange', label: `TAP ${k} TIME`, at: [x, 155], d: 12, min: 1, max: 2000, log: true, step: 1, unit: 'ms', ticks: 5, scale: [[1, '1'], [50, '50'], [2000, '2k']] },
    { kind: 'knob', key: `tap${k}_db`, cap: 'white', label: `TAP ${k} LEVEL`, at: [x, 132], d: 10, min: -60, max: 0, step: 0.5, unit: 'dB', ticks: 5, scale: [[-60, '-60'], [0, '0']] },
    { kind: 'knob', key: `tap${k}_pan`, label: `TAP ${k} PAN`, at: [x, 112], d: 9, min: -1, max: 1, step: 0.05, unit: '', ticks: 3, scale: [[-1, 'L'], [1, 'R']] },
    { kind: 'text', at: [x, 142.2], s: 'TIME', size: 1.8 },
    { kind: 'text', at: [x, 120.4], s: 'LEVEL', size: 1.8 },
    { kind: 'text', at: [x, 101], s: 'PAN', size: 1.8 },
    { kind: 'push', key: `tap${k}_on`, label: `TAP ${k} (lit: on)`, at: [x, 93], d: 7, colour: 'white' },
  ];
};

/**
 * The knob caps, one colour per kind of parameter, the same on every new DSP face (user, 2026-12-13: "give the
 * parameters coloured knob caps"): time and tempo orange, level / mix / threshold white, feedback red, rate / depth green,
 * frequency amber; ratio, range and pan stay black (shape, like Q on the equalisers).
 */
/** The M465E panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'times', at: [C, 182], w: 104 },
    ...tap(1), ...tap(2), ...tap(3), ...tap(4),
    { kind: 'knob', key: 'feedback_pct', cap: 'red', label: 'FEEDBACK', at: [16, 70], d: 14, min: 0, max: 95, step: 1, unit: '%', ticks: 5, scale: [[0, '0'], [50, '50'], [95, '95']] },
    { kind: 'text', at: [16, 56], s: 'FEEDBACK', size: 2 },
    { kind: 'knob', key: 'damp_hz', cap: 'amber', label: 'DAMP', at: [41, 70], d: 12, min: 500, max: 20000, log: true, step: 10, unit: 'Hz', ticks: 5, scale: [[500, '.5k'], [3000, '3k'], [20000, 'OFF']] },
    { kind: 'text', at: [41, 56], s: 'DAMP', size: 2 },
    { kind: 'knob', key: 'mix_pct', cap: 'white', label: 'MIX', at: [64, 70], d: 12, min: 0, max: 100, step: 1, unit: '%', ticks: 5, scale: [[0, 'DRY'], [50, '50'], [100, 'WET']] },
    { kind: 'text', at: [64, 56], s: 'MIX', size: 2 },
    { kind: 'html', key: 'bpm', at: [94, 82], w: 26 },
    { kind: 'knob', key: 'bpm', cap: 'orange', label: 'BPM', at: [87, 66], d: 9, min: 40, max: 240, step: 1, unit: 'BPM', ticks: 3, scale: [[40, '40'], [240, '240']] },
    { kind: 'html', key: 'take', at: [101, 66], w: 12 },
    { kind: 'push', key: 'sync', label: 'SYNC (lit: the taps on sixteenths at BPM)', at: [94, 50], d: 7, colour: 'white' },
    { kind: 'text', at: [94, 44], s: 'SYNC', size: 2 },
    // A piece of masking tape, as every module of the REVERB rack (user, 2026-12-10: "masking tape on each of these").
    { kind: 'html', key: 'tape', at: [40, 36], w: 60 },
    // key, a line, the lamp in a row as on the EQ (user, 2026-12-14: "button line.... light line the eq")
    { kind: 'led', label: 'IN', at: [104, 28], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [88, 28], to: [104, 28] },
    { kind: 'push', key: 'insert', label: 'IN (lit: echoing)', at: [88, 28], d: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's EQ / INS)
    keyName('ECHO', [88, 28]),
  ],
};

/** The times the taps play at, from the meters (SYNC snapped) or the settings. */
const times = (get: (k: number) => number) => [1, 2, 3, 4].map((k) => String(Math.round(get(k))).padStart(4)).join(' ');

/** Makes an M465E face with id `id`. Why: the REVERB view puts four in its third rack. */
export function m465e(id: string, rackBreak = false): InsertFace {
  return {
    id, label: 'MULTI-TAP ECHO', groups: [], panel: PANEL, units: 2, rackBreak,
    html: (s: Record<string, Setting>) => ({
      times: dotName(times((k) => +(s[`tap${k}_ms`] ?? 0)), 19, 'me-dm').replace('<span class="dm-name', '<span data-ir-screen="times" data-ir-cols="19" class="dm-name'),
      bpm: dotName(`${Math.round(+(s.bpm ?? 120))}`.padStart(3), 3, 'me-dm'),
      // The tempo of the BPM module (Tap apps/bpm, LOGGING ▸ BPM), taken once per push.
      take: `<button type="button" class="me-take" data-ir-mod="${id}" data-ir-key="bpm" data-ir-kind="bpm" data-ir-min="40" data-ir-max="240" title="BPM: take the tempo of the BPM module" aria-label="Take the tempo of the BPM module">♩</button>`,
    }),
    screens: (m): Record<string, string> => (m && typeof m.tap1_play_ms === 'number' ? { times: times((k) => +(m[`tap${k}_play_ms`] as number)) } : racks.online ? {} : { times: 'NO TAP' }),
  };
}
