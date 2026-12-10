#!/usr/bin/env python3
"""Deterministic brand SVG, icon PNG, social preview PNG, and real-output money-shot GIF generator for stillgate."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

REPO_ROOT = Path(__file__).resolve().parents[2]
DOCS_MEDIA = REPO_ROOT / "docs" / "media"
VERSION = "0.28.0"
VERSION_TAG = f"v{VERSION}"

THEMES = {
    "dark": {
        "bg0": "#0b1016",
        "bg1": "#0f1722",
        "bg2": "#090d13",
        "surface": "#141d29",
        "surface2": "#111924",
        "frame": "#243244",
        "stroke": "#314155",
        "title": "#f8fafc",
        "head": "#e2e8f0",
        "body": "#cbd5e1",
        "muted": "#94a3b8",
        "accent": "#10b981",
        "accent2": "#f59e0b",
        "acc_bg": "#0b2920",
        "acc_ink": "#6ee7b7",
        "green_bg": "#0c291b",
        "green_ink": "#86efac",
        "red_bg": "#311217",
        "red_ink": "#fca5a5",
        "amber_bg": "#2b1f09",
        "amber_ink": "#fcd34d",
    },
    "light": {
        "bg0": "#f8fafc",
        "bg1": "#f1f5f9",
        "bg2": "#e2e8f0",
        "surface": "#ffffff",
        "surface2": "#f1f5f9",
        "frame": "#cbd5e1",
        "stroke": "#cbd5e1",
        "title": "#0f172a",
        "head": "#1e293b",
        "body": "#334155",
        "muted": "#64748b",
        "accent": "#059669",
        "accent2": "#d97706",
        "acc_bg": "#d1fae5",
        "acc_ink": "#047857",
        "green_bg": "#dcfce7",
        "green_ink": "#15803d",
        "red_bg": "#fee2e2",
        "red_ink": "#b91c1c",
        "amber_bg": "#fef3c7",
        "amber_ink": "#b45309",
    },
}

FONT_SANS = "'Inter', system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif"
FONT_MONO = "'JetBrains Mono', 'SFMono-Regular', ui-monospace, Menlo, Consolas, monospace"


def render_icon_svg() -> str:
    return """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512" role="img" aria-label="stillgate icon">
  <title>stillgate icon</title>
  <defs>
    <linearGradient id="sg-bg" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#0f1722"/>
      <stop offset="100%" stop-color="#080c12"/>
    </linearGradient>
    <radialGradient id="sg-glow" cx="50%" cy="48%" r="54%">
      <stop offset="0%" stop-color="#10b981" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#10b981" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect x="16" y="16" width="480" height="480" rx="112" fill="url(#sg-bg)" stroke="#243244" stroke-width="6"/>
  <rect x="16" y="16" width="480" height="480" rx="112" fill="url(#sg-glow)"/>
  <line x1="128" y1="120" x2="128" y2="392" stroke="#334155" stroke-width="18" stroke-linecap="round"/>
  <line x1="384" y1="120" x2="384" y2="392" stroke="#334155" stroke-width="18" stroke-linecap="round"/>
  <rect x="108" y="128" width="296" height="256" rx="34" fill="#0b2920" fill-opacity="0.48" stroke="#f8fafc" stroke-width="18"/>
  <path d="M138 264 H196 L226 184 L268 332 L302 264 H374" fill="none" stroke="#10b981" stroke-width="24" stroke-linecap="round" stroke-linejoin="round"/>
  <circle cx="374" cy="264" r="20" fill="#f59e0b"/>
  <circle cx="374" cy="264" r="8" fill="#0b1016"/>
</svg>
"""


def render_lockup_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 388 62" width="388" height="62" role="img" aria-label="stillgate Gate Truth {VERSION_TAG}">
  <title>stillgate {VERSION_TAG} Gate Truth verification tool</title>
  <g transform="translate(2, 1)">
    <rect x="6" y="8" width="44" height="44" rx="11" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="2.6"/>
    <path d="M14 31 H20 L23 22 L28 39 L32 31 H42" fill="none" stroke="{p['accent']}" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/>
    <circle cx="42" cy="31" r="3.2" fill="{p['accent2']}"/>
  </g>
  <text x="64" y="40" fill="{p['title']}" font-family="{FONT_SANS}" font-size="31" font-weight="750" letter-spacing="-0.8">stillgate</text>
  <rect x="206" y="18" width="102" height="25" rx="12.5" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.2"/>
  <circle cx="221" cy="30.5" r="4" fill="{p['accent']}"/>
  <text x="231" y="34.5" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700" letter-spacing="0.6">GATE TRUTH</text>
  <rect x="316" y="18" width="66" height="25" rx="12.5" fill="{p['acc_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="349" y="34.5" text-anchor="middle" fill="{p['acc_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">{VERSION_TAG}</text>
</svg>
"""


def render_hero_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 390" width="960" height="390" role="img" aria-label="stillgate branch protection to verdict overview">
  <title>stillgate {VERSION_TAG} offline branch protection and ruleset reconciliation</title>
  <defs>
    <pattern id="grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['stroke']}" opacity="0.45"/>
    </pattern>
  </defs>
  <rect width="960" height="390" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect width="960" height="390" rx="20" fill="url(#grid-{mode})"/>
  <text x="30" y="40" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">REQUIRED CHECK PROOF  /  STILLGATE {VERSION_TAG}</text>
  <text x="30" y="70" fill="{p['title']}" font-family="{FONT_SANS}" font-size="22" font-weight="750">Green merge buttons lie. <tspan fill="{p['muted']}" font-size="15.5" font-weight="450">Prove every required check actually ran in CI history.</tspan></text>

  <rect x="28" y="96" width="318" height="232" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.4"/>
  <text x="46" y="122" fill="{p['acc_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">01  THREE LOCAL EXPORTS</text>
  <line x1="46" y1="134" x2="328" y2="134" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="158" fill="{p['body']}" font-family="{FONT_MONO}" font-size="10.5">protection.json (Classic + Rulesets)</text>
  <text x="46" y="176" fill="{p['green_ink']}" font-family="{FONT_MONO}" font-size="10.5">  checks: ci/build, app_id: 4201</text>
  <text x="46" y="203" fill="{p['body']}" font-family="{FONT_MONO}" font-size="10.5">.github/workflows/*.yml</text>
  <text x="46" y="221" fill="{p['amber_ink']}" font-family="{FONT_MONO}" font-size="10.5">  if:, paths:, matrix, merge_group</text>
  <text x="46" y="248" fill="{p['body']}" font-family="{FONT_MONO}" font-size="10.5">history.json (Jobs + Check Runs)</text>
  <text x="46" y="266" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">  jobs[], check_runs[], statuses[]</text>
  <text x="46" y="294" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">0 network calls  |  0 API tokens</text>

  <path d="M352 212 H368 M363 207 L368 212 L363 217" stroke="{p['accent']}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="374" y="96" width="232" height="232" rx="14" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="1.8"/>
  <text x="392" y="122" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">02  STILLGATE ENGINE</text>
  <line x1="392" y1="134" x2="588" y2="134" stroke="{p['stroke']}" stroke-width="1"/>
  <rect x="392" y="148" width="196" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="404" y="170" fill="{p['head']}" font-family="{FONT_MONO}" font-size="11">Strict Dup-Key JSON</text>
  <rect x="392" y="194" width="196" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="404" y="216" fill="{p['head']}" font-family="{FONT_MONO}" font-size="11">YAML 1.1 + Matrix</text>
  <rect x="392" y="240" width="196" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="404" y="262" fill="{p['head']}" font-family="{FONT_MONO}" font-size="11">App ID + Branch Scope</text>
  <rect x="392" y="286" width="196" height="28" rx="8" fill="{p['acc_bg']}" stroke="{p['accent']}" stroke-width="1"/>
  <text x="490" y="304" text-anchor="middle" fill="{p['acc_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">Pure Rust  |  Zero Deps</text>

  <path d="M612 212 H628 M623 207 L628 212 L623 217" stroke="{p['accent']}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="634" y="96" width="298" height="232" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.4"/>
  <text x="652" y="122" fill="{p['acc_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">03  RECONCILED REPORT</text>
  <line x1="652" y1="134" x2="914" y2="134" stroke="{p['stroke']}" stroke-width="1"/>

  <rect x="652" y="148" width="262" height="44" rx="9" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1.2"/>
  <text x="664" y="166" fill="{p['title']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">ci / build</text>
  <text x="902" y="166" text-anchor="end" fill="{p['green_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="750">ALIVE</text>
  <text x="664" y="183" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10">last_run_date: 2026-10-15</text>

  <rect x="652" y="202" width="262" height="44" rx="9" fill="{p['red_bg']}" stroke="{p['red_ink']}" stroke-width="1.2"/>
  <text x="664" y="220" fill="{p['title']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">ci / package</text>
  <text x="902" y="220" text-anchor="end" fill="{p['red_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="750">NO_PRODUCER</text>
  <text x="664" y="237" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10">stale run: 2026-09-20 (renamed)</text>

  <rect x="652" y="256" width="262" height="56" rx="9" fill="{p['amber_bg']}" stroke="{p['amber_ink']}" stroke-width="1.2"/>
  <text x="664" y="278" fill="{p['amber_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="750">--check -&gt; EXIT 1</text>
  <text x="664" y="298" fill="{p['body']}" font-family="{FONT_MONO}" font-size="10">stillgate-report/1 + --repos</text>

  <rect x="28" y="342" width="904" height="32" rx="9" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="362" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="11">Static Linux musl, macOS, Windows + Browser WASM  |  GitHub Action + --repos Batch</text>
</svg>
"""


def render_how_it_works_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 408" width="960" height="408" role="img" aria-label="How stillgate works">
  <title>How stillgate works from protection ingestion to deterministic verdict</title>
  <rect width="960" height="408" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="30" y="42" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">ARCHITECTURE PIPELINE  /  STILLGATE</text>
  <text x="30" y="72" fill="{p['title']}" font-family="{FONT_SANS}" font-size="22" font-weight="750">Did the required check run?  <tspan fill="{p['muted']}" font-size="14.5" font-weight="450">Three local sources reconciled into four unambiguous verdicts.</tspan></text>

  <rect x="28" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="46" y="122" width="42" height="26" rx="8" fill="{p['acc_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="67" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">01</text>
  <text x="46" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">PROTECTION JSON</text>
  <line x1="46" y1="190" x2="224" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="46" dy="0">Reads classic protection,</tspan><tspan x="46" dy="19">Rulesets, and app pins</tspan><tspan x="46" dy="19">(integration_id) while</tspan><tspan x="46" dy="19">refusing duplicate keys</tspan></text>
  <path d="M245 218 H255 M251 214 L255 218 L251 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="258" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="276" y="122" width="42" height="26" rx="8" fill="{p['acc_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="297" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">02</text>
  <text x="276" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">WORKFLOW SCOPE</text>
  <line x1="276" y1="190" x2="454" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="276" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="276" dy="0">Evaluates push, PR,</tspan><tspan x="276" dy="19">merge_group, branch</tspan><tspan x="276" dy="19">globs, paths filters,</tspan><tspan x="276" dy="19">if conditions, and matrix</tspan></text>
  <path d="M475 218 H485 M481 214 L485 218 L481 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="488" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="506" y="122" width="42" height="26" rx="8" fill="{p['acc_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="527" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">03</text>
  <text x="506" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">HISTORY MATCH</text>
  <line x1="506" y1="190" x2="684" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="506" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="506" dy="0">Scopes jobs by exact</tspan><tspan x="506" dy="19">workflow, matches App</tspan><tspan x="506" dy="19">check_runs by app.id,</tspan><tspan x="506" dy="19">and reads statuses[]</tspan></text>
  <path d="M705 218 H715 M711 214 L715 218 L711 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="718" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="736" y="122" width="42" height="26" rx="8" fill="{p['acc_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="757" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">04</text>
  <text x="736" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">FOUR VERDICTS</text>
  <line x1="736" y1="190" x2="914" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="736" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="736" dy="0">Classifies alive,</tspan><tspan x="736" dy="19">skipped_only, never_run,</tspan><tspan x="736" dy="19">or no_producer in</tspan><tspan x="736" dy="19">stillgate-report/1</tspan></text>

  <rect x="28" y="350" width="904" height="38" rx="10" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <circle cx="48" cy="369" r="4.5" fill="{p['green_ink']}"/>
  <text x="62" y="373.5" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="11.5">Zero network calls in binary  |  --repos multi-repo batch  |  wasm32 browser playground ready</text>
</svg>
"""


def render_gate_truth_arc_svg(mode: str) -> str:
    p = THEMES[mode]
    cards = [
        ("01", "stillgate", "Did it run?", ["Reconciles required", "checks, workflows,", "and run history"], True),
        ("02", "finaltree", "What did it run on?", ["Verifies the exact", "tree CI evaluated", "vs merged"], False),
        ("03", "blindgate", "What did it read?", ["Diffs strace file", "reads against", "claimed surfaces"], False),
        ("04", "ostensible", "Can the test fail?", ["Scans mock", "tautologies and", "runs 4-family", "mutants"], False),
        ("05", "canaryfield", "Does CI catch bugs?", ["Plants 260+ defect", "classes to score", "gate catch rates"], False),
        ("06", "greenharvest", "Does it earn runtime?", ["Weighs marginal", "catch value per", "second of CI time"], False),
    ]
    blocks = []
    for idx, (num, name, q, lines, active) in enumerate(cards):
        x = 24 + idx * 153
        fill = p["acc_bg"] if active else p["surface"]
        stroke = p["accent"] if active else p["stroke"]
        sw = "2.2" if active else "1.3"
        q_fill = p["accent"] if active else p["title"]
        badge = (
            f'<rect x="{x+12}" y="100" width="68" height="20" rx="10" fill="{p["accent"]}"/>'
            f'<text x="{x+46}" y="113.5" text-anchor="middle" fill="{p["bg0"]}" font-family="{FONT_MONO}" font-size="9.5" font-weight="800">THIS REPO</text>'
            if active
            else f'<text x="{x+12}" y="114" fill="{p["muted"]}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">{num}</text>'
        )
        tspans = "".join(
            f'<tspan x="{x+12}" dy="{0 if i == 0 else 16}">{ln}</tspan>'
            for i, ln in enumerate(lines)
        )
        blocks.append(
            f'<rect x="{x}" y="88" width="143" height="196" rx="12" fill="{fill}" stroke="{stroke}" stroke-width="{sw}"/>'
            f'{badge}'
            f'<text x="{x+12}" y="144" fill="{p["title"]}" font-family="{FONT_MONO}" font-size="14" font-weight="750">{name}</text>'
            f'<text x="{x+12}" y="168" fill="{q_fill}" font-family="{FONT_SANS}" font-size="12.5" font-weight="700">{q}</text>'
            f'<line x1="{x+12}" y1="180" x2="{x+131}" y2="180" stroke="{p["stroke"]}" stroke-width="1"/>'
            f'<text x="{x+12}" y="202" fill="{p["body"]}" font-family="{FONT_SANS}" font-size="11.5">{tspans}</text>'
        )
    joined = "\n  ".join(blocks)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 310" width="960" height="310" role="img" aria-label="Gate Truth verification suite architecture">
  <title>The Gate Truth verification arc showing where stillgate sits among its siblings</title>
  <rect width="960" height="310" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="26" y="38" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">THE GATE TRUTH SUITE  /  SIX ORTHOGONAL QUESTIONS</text>
  <text x="26" y="66" fill="{p['title']}" font-family="{FONT_SANS}" font-size="19" font-weight="750">A green merge button is an assumption until every layer of the gate is proven.</text>
  {joined}
</svg>
"""


def render_social_card_svg() -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640" role="img" aria-label="stillgate social card">
  <title>stillgate {VERSION_TAG} Offline branch-protection and ruleset vs CI history reconciler</title>
  <defs>
    <radialGradient id="sc-glow" cx="24%" cy="34%" r="58%">
      <stop offset="0%" stop-color="#0b2d22"/>
      <stop offset="55%" stop-color="#0b131d"/>
      <stop offset="100%" stop-color="#070a0f"/>
    </radialGradient>
    <pattern id="sc-dots" width="28" height="28" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1.15" fill="#233244"/>
    </pattern>
  </defs>
  <rect width="1280" height="640" fill="url(#sc-glow)"/>
  <rect width="1280" height="640" fill="url(#sc-dots)" opacity="0.65"/>

  <text x="58" y="68" fill="#94a3b8" font-family="{FONT_MONO}" font-size="19" font-weight="600">github.com/david-engelmann/stillgate</text>
  <rect x="1116" y="42" width="106" height="36" rx="18" fill="#0b2920" stroke="#10b981" stroke-width="1.5"/>
  <text x="1169" y="66" text-anchor="middle" fill="#6ee7b7" font-family="{FONT_MONO}" font-size="16" font-weight="700">{VERSION_TAG}</text>

  <g transform="translate(58, 178)">
    <rect x="0" y="0" width="74" height="74" rx="18" fill="#0f1722" stroke="#10b981" stroke-width="2.6"/>
    <path d="M14 37 H25 L31 20 L39 52 L45 37 H60" fill="none" stroke="#10b981" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
    <circle cx="60" cy="37" r="4.5" fill="#f59e0b"/>
  </g>

  <text x="152" y="236" fill="#f8fafc" font-family="{FONT_SANS}" font-size="68" font-weight="800" letter-spacing="-1.6">stillgate</text>
  <text x="58" y="308" fill="#f8fafc" font-family="{FONT_SANS}" font-size="34" font-weight="750">Verify required CI checks</text>
  <text x="58" y="350" fill="#f8fafc" font-family="{FONT_SANS}" font-size="34" font-weight="750">actually ran against history</text>
  <text x="58" y="400" fill="#94a3b8" font-family="{FONT_SANS}" font-size="20">Reconcile branch protection, Rulesets, App pins,</text>
  <text x="58" y="429" fill="#94a3b8" font-family="{FONT_SANS}" font-size="20">workflows, and run logs with zero network calls.</text>

  <rect x="708" y="182" width="514" height="278" rx="18" fill="#101824" stroke="#263649" stroke-width="1.6"/>
  <rect x="728" y="204" width="474" height="52" rx="10" fill="#0c291b" stroke="#10b981" stroke-width="1.4"/>
  <text x="748" y="236" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="16">ci / build</text>
  <text x="1182" y="236" text-anchor="end" fill="#86efac" font-family="{FONT_MONO}" font-size="16" font-weight="750">ALIVE (2026-10-15)</text>

  <rect x="728" y="268" width="474" height="52" rx="10" fill="#2b1f09" stroke="#f59e0b" stroke-width="1.4"/>
  <text x="748" y="300" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="16">ci / lint (if: PR)</text>
  <text x="1182" y="300" text-anchor="end" fill="#fcd34d" font-family="{FONT_MONO}" font-size="16" font-weight="750">SKIPPED_ONLY</text>

  <rect x="728" y="332" width="474" height="52" rx="10" fill="#311217" stroke="#f87171" stroke-width="1.4"/>
  <text x="748" y="364" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="16">ci / package (renamed)</text>
  <text x="1182" y="364" text-anchor="end" fill="#fca5a5" font-family="{FONT_MONO}" font-size="16" font-weight="750">NO_PRODUCER</text>

  <rect x="728" y="396" width="474" height="46" rx="10" fill="#0b2920" stroke="#10b981" stroke-width="1.4"/>
  <text x="748" y="424" fill="#6ee7b7" font-family="{FONT_MONO}" font-size="15.5" font-weight="700">--check -&gt; EXIT 1</text>
  <text x="1182" y="424" text-anchor="end" fill="#cbd5e1" font-family="{FONT_MONO}" font-size="15">stillgate-report/1</text>

  <rect x="58" y="532" width="184" height="44" rx="22" fill="#0b2920" stroke="#10b981" stroke-width="1.4"/>
  <text x="150" y="560" text-anchor="middle" fill="#6ee7b7" font-family="{FONT_MONO}" font-size="15" font-weight="700">Zero-Dep Rust</text>

  <rect x="258" y="532" width="210" height="44" rx="22" fill="#131c28" stroke="#334155" stroke-width="1.3"/>
  <text x="363" y="560" text-anchor="middle" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="15" font-weight="600">Rulesets + Apps</text>

  <rect x="484" y="532" width="204" height="44" rx="22" fill="#131c28" stroke="#334155" stroke-width="1.3"/>
  <text x="586" y="560" text-anchor="middle" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="15" font-weight="600">WASM Playground</text>

  <rect x="704" y="532" width="190" height="44" rx="22" fill="#131c28" stroke="#334155" stroke-width="1.3"/>
  <text x="799" y="560" text-anchor="middle" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="15" font-weight="600">GitHub Action</text>

  <rect x="910" y="532" width="232" height="44" rx="22" fill="#131c28" stroke="#334155" stroke-width="1.3"/>
  <text x="1026" y="560" text-anchor="middle" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="15" font-weight="600">Multi-Repo --repos</text>
</svg>
"""


def png_dimensions(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a valid PNG"
    width, height = struct.unpack(">II", data[16:24])
    return width, height


def chrome_render_svg_to_png(svg_path: Path, png_path: Path, width: int, height: int) -> None:
    chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    if not chrome.exists():
        raise FileNotFoundError("Google Chrome not found for PNG rendering")
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        tmp = Path(tmpdir)
        html = tmp / "render.html"
        svg_uri = svg_path.resolve().as_uri()
        html.write_text(
            f"""<!DOCTYPE html><html><body style="margin:0;padding:0;overflow:hidden;background:transparent;">
<img src="{svg_uri}" style="display:block;width:{width}px;height:{height}px;">
</body></html>""",
            encoding="utf-8",
        )
        subprocess.run(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--hide-scrollbars",
                "--default-background-color=00000000",
                f"--window-size={width},{height}",
                f"--screenshot={png_path}",
                html.resolve().as_uri(),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
    got_w, got_h = png_dimensions(png_path)
    assert (got_w, got_h) == (width, height), f"expected {width}x{height}, got {got_w}x{got_h}"


def build_real_demo_cast(binary: Path, scratch: Path) -> Path:
    """Run real stillgate commands against examples/ to produce an authentic asciinema v2 cast."""
    def run_cli(args: list[str]) -> tuple[int, str]:
        proc = subprocess.run(
            [str(binary), *args],
            text=True,
            capture_output=True,
            cwd=REPO_ROOT,
        )
        return proc.returncode, (proc.stdout or proc.stderr).rstrip()

    _, ver_out = run_cli(["--version"])
    _, md_out = run_cli([
        "--protection", "examples/protection.json",
        "--workflows", "examples/workflows",
        "--history", "examples/history.json",
        "--markdown",
    ])
    chk_code, _ = run_cli([
        "--protection", "examples/protection.json",
        "--workflows", "examples/workflows",
        "--history", "examples/history.json",
        "--check",
    ])
    _, batch_md = run_cli([
        "--repos", "examples/multi-repo/repos.json",
        "--markdown",
    ])

    events: list[list[object]] = []
    t = 0.0

    def emit(text: str, dt: float = 0.035) -> None:
        nonlocal t
        t = round(t + dt, 3)
        events.append([t, "o", text.replace("\n", "\r\n")])

    def type_cmd(cmd: str) -> None:
        emit("\x1b[1;32m$\x1b[0m ", 0.25)
        for ch in cmd:
            emit(ch, 0.016)
        emit("\r\n", 0.14)

    def color_md_lines(raw: str) -> list[str]:
        out = []
        for ln in raw.splitlines():
            if "| alive |" in ln:
                out.append(f"\x1b[1;32m{ln}\x1b[0m")
            elif "skipped only" in ln:
                out.append(f"\x1b[1;33m{ln}\x1b[0m")
            elif "no producer" in ln or "never ran" in ln:
                out.append(f"\x1b[1;31m{ln}\x1b[0m")
            elif ln.startswith("#"):
                out.append(f"\x1b[1;37m{ln}\x1b[0m")
            else:
                out.append(ln)
        return out

    emit(
        f"\x1b[2J\x1b[H\x1b[1;32m# {ver_out} | offline branch-protection & ruleset vs CI history reconciliation\x1b[0m\r\n\r\n",
        0.15,
    )

    type_cmd("stillgate --protection examples/protection.json --workflows examples/workflows --history examples/history.json --markdown")
    emit("\r\n".join(color_md_lines(md_out)) + "\r\n\r\n", 1.9)

    type_cmd("stillgate --protection examples/protection.json --workflows examples/workflows --history examples/history.json --check > /dev/null; echo \"exit $?\"")
    emit(f"\x1b[1;31mexit {chk_code}\x1b[0m  \x1b[33m# 3 of 4 required checks exist only on paper (renamed, skipped, path-filtered)\x1b[0m\r\n\r\n", 1.6)

    type_cmd("stillgate --repos examples/multi-repo/repos.json --markdown")
    emit("\r\n".join(color_md_lines(batch_md)) + "\r\n", 2.4)

    cast_path = scratch / "money-shot.cast"
    header = json.dumps({"version": 2, "width": 152, "height": 31, "title": f"stillgate {VERSION_TAG}"})
    lines = [header, *(json.dumps(ev) for ev in events)]
    cast_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return cast_path


def render_demo_gif_and_poster() -> None:
    agg = shutil.which("agg") or "/opt/homebrew/bin/agg"
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    binary = REPO_ROOT / "target" / "release" / "stillgate"
    assert binary.is_file(), f"build release binary first at {binary}"
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        scratch = Path(tmpdir)
        cast_path = build_real_demo_cast(binary, scratch)
        gif_path = DOCS_MEDIA / "money-shot.gif"
        poster_path = DOCS_MEDIA / "money-shot-poster.png"
        subprocess.run(
            [
                agg,
                "--theme",
                "monokai",
                "--font-size",
                "16",
                "--cols",
                "152",
                "--rows",
                "31",
                str(cast_path),
                str(gif_path),
            ],
            check=True,
        )
        frames_dir = scratch / "frames"
        frames_dir.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [
                ffmpeg,
                "-y",
                "-i",
                str(gif_path),
                str(frames_dir / "frame_%04d.png"),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        all_frames = sorted(frames_dir.glob("frame_*.png"))
        assert all_frames, "ffmpeg extracted zero frames from money-shot.gif"
        shutil.copyfile(all_frames[-1], poster_path)
        assert gif_path.stat().st_size < 2_500_000, f"money-shot.gif too large: {gif_path.stat().st_size}"
        png_dimensions(poster_path)


def generated_svgs() -> dict[Path, str]:
    out: dict[Path, str] = {
        DOCS_MEDIA / "icon.svg": render_icon_svg(),
        DOCS_MEDIA / "social-card.svg": render_social_card_svg(),
    }
    for mode in ("dark", "light"):
        out[DOCS_MEDIA / f"stillgate-lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"hero-{mode}.svg"] = render_hero_svg(mode)
        out[DOCS_MEDIA / f"how-it-works-{mode}.svg"] = render_how_it_works_svg(mode)
        out[DOCS_MEDIA / f"gate-truth-arc-{mode}.svg"] = render_gate_truth_arc_svg(mode)
    return out


def validate_svg_file(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    assert "\u2014" not in text and "\u2013" not in text, f"dash found in {path}"
    ET.fromstring(text)


def main() -> int:
    parser = argparse.ArgumentParser(description="Render deterministic stillgate brand visuals and money shot")
    parser.add_argument("--skip-gif", action="store_true", help="Only render SVGs and PNGs")
    parser.add_argument("--check", action="store_true", help="Verify committed SVGs match generator output without modifying files")
    args = parser.parse_args()

    svgs = generated_svgs()
    if args.check:
        mismatches = []
        for path, expected in svgs.items():
            if not path.is_file():
                mismatches.append(f"missing {path.relative_to(REPO_ROOT)}")
                continue
            actual = path.read_text(encoding="utf-8")
            if actual != expected:
                mismatches.append(f"stale SVG {path.relative_to(REPO_ROOT)}")
            validate_svg_file(path)
        for req_bin in ("icon.png", "social-card.png", "money-shot.gif", "money-shot-poster.png"):
            if not (DOCS_MEDIA / req_bin).is_file():
                mismatches.append(f"missing docs/media/{req_bin}")
        if mismatches:
            print("\n".join(mismatches), file=sys.stderr)
            return 1
        print(f"Verified {len(svgs)} SVGs and 4 binary media assets in {DOCS_MEDIA}")
        return 0

    DOCS_MEDIA.mkdir(parents=True, exist_ok=True)
    for path, content in svgs.items():
        path.write_text(content, encoding="utf-8")
        validate_svg_file(path)

    chrome_render_svg_to_png(DOCS_MEDIA / "icon.svg", DOCS_MEDIA / "icon.png", 512, 512)
    chrome_render_svg_to_png(DOCS_MEDIA / "social-card.svg", DOCS_MEDIA / "social-card.png", 1280, 640)

    if not args.skip_gif:
        render_demo_gif_and_poster()

    print(f"Rendered stillgate {VERSION_TAG} assets in {DOCS_MEDIA}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
