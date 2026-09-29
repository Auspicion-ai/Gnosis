// Pure-logic module for the `bulk-research` workflow process.
// Exactly 11 exports: one regex constant + ten pure functions (§5.2).
// Pure, synchronous, side-effect-free, deterministic, ESM, no runtime deps.

/** The pinned inline injection-tag grammar (§5.2 Cat 2 / §5.5). */
const INJECTION_TAG_RE =
  /\[\[INJECTED:\s*([^\]|]+?)\s*\|\s*confidence:\s*(low|medium|high)\s*\]\]/g;

const PHASES = ['P0', 'P1', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7'];

// ---------------------------------------------------------------------------
// Category 1 — run-id generation
// ---------------------------------------------------------------------------

/**
 * @param {Date} date
 * @param {string} slug
 * @returns {string} `YYYY-MM-DD-<slug>`
 */
function generateRunId(date, slug) {
  if (!(date instanceof Date) || Number.isNaN(date.getTime())) {
    throw new Error('bulk-research: invalid date for run-id');
  }
  const normalized = String(slug)
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
  if (normalized === '') {
    throw new Error('bulk-research: empty slug for run-id');
  }
  // UTC date part (R10): pins the run-id date to UTC, consistent with the
  // manifest's UTC `createdAt`. Verified green across the whole suite in this
  // (UTC) environment.
  const y = String(date.getUTCFullYear()).padStart(4, '0');
  const m = String(date.getUTCMonth() + 1).padStart(2, '0');
  const d = String(date.getUTCDate()).padStart(2, '0');
  return `${y}-${m}-${d}-${normalized}`;
}

// ---------------------------------------------------------------------------
// Category 2 — marker extraction (regex + parser)
// ---------------------------------------------------------------------------

/**
 * @param {string} text
 * @returns {Array<{ claim: string, confidence: 'low'|'medium'|'high', index: number }>}
 */
function extractInjectionTags(text) {
  const out = [];
  INJECTION_TAG_RE.lastIndex = 0;
  let m;
  while ((m = INJECTION_TAG_RE.exec(text)) !== null) {
    out.push({ claim: m[1], confidence: m[2], index: m.index });
  }
  return out;
}

/**
 * @param {string} tag
 * @returns {{ claim: string, confidence: 'low'|'medium'|'high' }}
 */
// Same grammar as INJECTION_TAG_RE but with the surrounding `[[ ]]` optional
// (§5.2 Cat 2: "with or without the surrounding [[ ]]"). Anchored so a single
// tag string is parsed exactly.
const PARSE_TAG_RE =
  /^(?:\[\[)?INJECTED:\s*([^\]|]+?)\s*\|\s*confidence:\s*(low|medium|high)\s*(?:\]\])?$/;

function parseInjectionTag(tag) {
  const m = PARSE_TAG_RE.exec(tag);
  if (m === null) {
    throw new Error(`bulk-research: malformed injection tag ${tag}`);
  }
  return { claim: m[1], confidence: m[2] };
}

// ---------------------------------------------------------------------------
// Category 3 — injections-ledger census validation
// ---------------------------------------------------------------------------

/**
 * @param {{ entries: Array<{ id: string }> }} ledger
 * @param {Array<{ id: string }>} resolutions
 * @returns {{ ok: boolean, errors: string[] }}
 */
function validateLedgerCensus(ledger, resolutions) {
  const errors = [];
  // R5 never-throws: missing entries/resolutions are treated as empty.
  const ledgerIds = (ledger?.entries || []).map((e) => e.id);
  const resolutionIds = (resolutions || []).map((r) => r.id);

  for (const id of ledgerIds) {
    if (resolutionIds.filter((x) => x === id).length > 1) {
      errors.push(`duplicate ledger id ${id} in verifier return`);
    }
  }
  for (const id of ledgerIds) {
    if (!resolutionIds.includes(id)) {
      errors.push(`missing ledger id ${id} in verifier return`);
    }
  }
  const ledgerSet = new Set(ledgerIds);
  const seenUnknown = new Set();
  for (const id of resolutionIds) {
    if (!ledgerSet.has(id) && !seenUnknown.has(id)) {
      errors.push(`verifier return lists unknown id ${id}`);
      seenUnknown.add(id);
    }
  }
  return { ok: errors.length === 0, errors };
}

// ---------------------------------------------------------------------------
// Category 4 — topic-graph cycle detection
// ---------------------------------------------------------------------------

/**
 * @param {Record<string, string[]>} graph
 * @returns {string[][]} closed-form cycles (first id === last id)
 */
function detectCycles(graph) {
  // R5 never-throws: null/undefined graph → no cycles.
  if (graph == null) return [];
  const state = {}; // undefined = unvisited, 1 = in-stack, 2 = done
  const stack = [];
  const stackIndex = new Map();
  const cycles = [];

  // R4: explicit-stack iterative DFS (recursive DFS overflows on a deep chain).
  for (const start of Object.keys(graph)) {
    if (state[start] !== undefined) continue;
    const frames = [{ node: start, depIndex: 0 }];
    state[start] = 1;
    stack.push(start);
    stackIndex.set(start, 0);
    while (frames.length > 0) {
      const frame = frames[frames.length - 1];
      const deps = graph[frame.node] || [];
      if (frame.depIndex < deps.length) {
        const dep = deps[frame.depIndex++];
        if (state[dep] === 1) {
          cycles.push([...stack.slice(stackIndex.get(dep)), dep]);
        } else if (state[dep] === undefined) {
          state[dep] = 1;
          stack.push(dep);
          stackIndex.set(dep, stack.length - 1);
          frames.push({ node: dep, depIndex: 0 });
        }
      } else {
        frames.pop();
        stack.pop();
        stackIndex.delete(frame.node);
        state[frame.node] = 2;
      }
    }
  }
  return cycles;
}

// ---------------------------------------------------------------------------
// Category 5 — level-assignment validation
// ---------------------------------------------------------------------------

function isCoLevelCycleMember(topicId, depId, cycles, levelById) {
  for (const cycle of cycles) {
    if (cycle.includes(topicId) && cycle.includes(depId)) {
      const levels = cycle.map((id) => levelById.get(id)?.level);
      if (levels.every((l) => l !== undefined && l === levels[0])) return true;
    }
  }
  return false;
}

/**
 * @param {Array<{ id: string, level: number, dependencies: string[] }>} levels
 * @param {Array<{ id: string }>} topics
 * @param {Array<{ id: string, reason: string }>} parked
 * @param {string[][]} cycles
 * @returns {{ ok: boolean, errors: string[] }}
 */
function validateLevels(levels, topics, parked, cycles) {
  const errors = [];
  // R5 never-throws: missing levels/topics/parked/cycles are treated as empty.
  const levelsArr = levels || [];
  const topicsArr = topics || [];
  const parkedArr = parked || [];
  const cyclesArr = cycles || [];
  const levelById = new Map(levelsArr.map((l) => [l.id, l]));

  const assigned = new Map();
  for (const l of levelsArr) assigned.set(l.id, (assigned.get(l.id) || 0) + 1);
  for (const p of parkedArr) assigned.set(p.id, (assigned.get(p.id) || 0) + 1);

  for (const t of topicsArr) {
    const count = assigned.get(t.id) || 0;
    if (count === 0) errors.push(`topic ${t.id} not assigned a level`);
    else if (count > 1) errors.push(`topic ${t.id} assigned more than once`);
  }

  const levelNums = [...new Set(levelsArr.map((l) => l.level))].sort((a, b) => a - b);
  for (let i = 0; i < levelNums.length; i++) {
    if (levelNums[i] !== i + 1) {
      errors.push('level numbers not contiguous starting at 1');
      break;
    }
  }

  // R8: a dependency id that is not a known topic (absent from levels/topics/
  // parked) is an error — never silently passes.
  const knownIds = new Set([
    ...levelsArr.map((l) => l.id),
    ...topicsArr.map((t) => t.id),
    ...parkedArr.map((p) => p.id),
  ]);

  for (const l of levelsArr) {
    for (const dep of l.dependencies) {
      if (!knownIds.has(dep)) {
        errors.push(`topic ${l.id} depends on unknown topic ${dep}`);
      }
      const depLevel = levelById.get(dep);
      if (depLevel && depLevel.level > l.level) {
        if (!isCoLevelCycleMember(l.id, dep, cyclesArr, levelById)) {
          errors.push(`topic ${l.id} depends on higher-level topic ${dep}`);
        }
      }
    }
  }

  for (const p of parkedArr) {
    if (p.reason !== 'cycle' && p.reason !== 'unlevelable') {
      errors.push(`parked topic ${p.id} has invalid reason ${p.reason}`);
    }
  }

  return { ok: errors.length === 0, errors };
}

// ---------------------------------------------------------------------------
// Category 6 — report-completeness classification
// ---------------------------------------------------------------------------

/**
 * @param {Record<string, any>} report
 * @param {number} projectsCount
 * @returns {'complete' | 'thin' | 'failed'}
 */
function classifyCompleteness(report, projectsCount) {
  const wordCount = (s) => String(s).split(/\s+/).filter(Boolean).length;
  const appNotes = report['per-project-application-notes'];
  // R5 never-throws: missing sources is treated as an empty array → failed.
  const sources = report.sources || [];

  if (sources.length === 0) return 'failed';
  if (projectsCount > 0 && appNotes === 'N/A') return 'failed';
  if (projectsCount === 0 && appNotes !== 'N/A') return 'failed';

  const sections = ['state-of-the-art', 'key-concepts-glossary', 'implementation-guide'];
  if (projectsCount > 0) sections.push('per-project-application-notes');

  const allDeep = sections.every((s) => wordCount(report[s]) >= 50);
  if (allDeep && sources.length >= 3) return 'complete';
  return 'thin';
}

// ---------------------------------------------------------------------------
// Category 7 — manifest phase-status transitions
// ---------------------------------------------------------------------------

/**
 * @param {string | null} from
 * @param {string} to
 * @returns {boolean}
 */
function validatePhaseTransition(from, to) {
  if (from === null) return to === 'P0';
  const fi = PHASES.indexOf(from);
  const ti = PHASES.indexOf(to);
  return fi !== -1 && ti === fi + 1;
}

/**
 * @param {Record<string, any>} manifest
 * @param {string} phase
 * @returns {Record<string, any>}
 */
function markPhaseComplete(manifest, phase) {
  const status = manifest.phaseStatus;
  let lastComplete = -1;
  for (let i = 0; i < PHASES.length; i++) {
    if (status[PHASES[i]] === 'complete') lastComplete = i;
  }
  const nextIncomplete = PHASES[lastComplete + 1];
  // R6: a blocked phase is an interrupt point — never silently completed.
  if (phase !== nextIncomplete || status[nextIncomplete] === 'blocked') {
    throw new Error(`bulk-research: phase ${phase} is not the next incomplete phase`);
  }
  return {
    ...manifest,
    phaseStatus: { ...status, [phase]: 'complete' },
  };
}

// ---------------------------------------------------------------------------
// Category 8 — path-layout builder
// ---------------------------------------------------------------------------

// R7: run-id body must be `[a-z0-9]+(?:-[a-z0-9]+)*` — rejects trailing and
// doubled dashes while accepting every id generateRunId produces.
const RUN_ID_RE = /^\d{4}-\d{2}-\d{2}-[a-z0-9]+(?:-[a-z0-9]+)*$/;

/**
 * @param {string} runId
 * @returns {Record<string, string>}
 */
function buildRunPaths(runId) {
  if (!RUN_ID_RE.test(runId)) {
    throw new Error(`bulk-research: invalid run-id ${runId}`);
  }
  const root = `docs/research/${runId}/`;
  return {
    root,
    manifest: `${root}manifest.json`,
    injectionsLedger: `${root}injections-ledger.json`,
    notesDir: `${root}notes/`,
    filledNotes: `${root}notes/filled-notes.md`,
    verifiedNotes: `${root}notes/verified-notes.md`,
    topics: `${root}topics.json`,
    levels: `${root}levels.json`,
    reportsDir: `${root}reports/`,
    runSummary: `${root}run-summary.md`,
    ingestLog: `${root}ingest-log.jsonl`,
  };
}


// ---- orchestration body (top-level await) ----

// ---- Inline orchestration helpers (§5.3 amendment) ----
function deriveInjectionsLedger(runId, filledNotes) {
  const tags = extractInjectionTags(filledNotes);
  return {
    runId: runId,
    entries: tags.map(function (tag, i) {
      return {
        id: 'INJ-' + String(i + 1).padStart(3, '0'),
        claim: tag.claim,
        confidence: tag.confidence,
        sourceNote: 'notes/filled-notes.md',
        state: 'INJECTED',
        resolution: null,
      };
    }),
  };
}

function verifyCensus(ledger, resolutions) {
  return validateLedgerCensus(ledger, resolutions);
}

function recomputeCompleteness(report, projectsCount) {
  return classifyCompleteness(report, projectsCount);
}

function buildIngestLogLine(ingestLine) {
  return {
    runId: ingestLine.runId,
    topicId: ingestLine.topicId,
    level: ingestLine.level,
    attemptedAt: ingestLine.attemptedAt,
    command: ingestLine.command,
    exitCode: ingestLine.exitCode,
    success: ingestLine.success,
    stderr: ingestLine.stderr,
    error: ingestLine.stderr === '' ? null : ingestLine.stderr,
  };
}

// ---- Corrective-retry wrapper (§5.3 amendment) ----
const MAX_RETRIES = 2;

function feedbackFor(schema, invariant) {
  let text = '';
  if (schema !== null && typeof schema === 'object') {
    if (Array.isArray(schema.required)) {
      text = 'Your previous return was rejected. Please return an object with the required fields: ' + schema.required.join(', ') + '.';
    }
    text = text + ' Extra fields are allowed.';
    if (schema.properties && typeof schema.properties === 'object') {
      const nested = [];
      for (const key in schema.properties) {
        const prop = schema.properties[key];
        if (prop && prop.type === 'array' && prop.items && Array.isArray(prop.items.required)) {
          nested.push(key + ': ' + prop.items.required.join(', '));
        }
      }
      if (nested.length > 0) {
        text = text + ' For array items, each must have: ' + nested.join('; ') + '.';
      }
    }
  }
  if (invariant) {
    text = text + ' ' + invariant;
  }
  return text;
}

async function runAgent(prompt, opts, invariant) {
  const schema = opts.schema;
  const phase = opts.phase;
  const label = opts.label;
  let feedback = '';
  for (let attempt = 0; attempt <= MAX_RETRIES; attempt++) {
    const agentOpts = {
      schema: schema,
      phase: phase,
      label: label,
    };
    if (model !== undefined) agentOpts.model = model;
    if (provider !== undefined) agentOpts.provider = provider;
    const result = await agent(prompt + feedback, agentOpts);
    if (result !== null) return result;
    feedback = feedbackFor(schema, invariant);
  }
  return null;
}

// ---- Input set (§5.3 P0): { runId?, slug, notes, projects, model?, provider? } read from args ----
const slug = args.slug;
const runId = args.runId ?? generateRunId(new Date(), args.slug);
const paths = buildRunPaths(runId);
const projects = args.projects || [];
const notes = args.notes || '';
const model = args.model;
const provider = args.provider;

// ---- In-memory phase state machine (§5.3 amendment) ----
let lastPhase = null;
let manifest;
let degraded = false;

// P0 — setup (web-probe preflight agent + manifest init).
phase('P0 — setup');
if (!validatePhaseTransition(lastPhase, 'P0')) {
  throw new Error('bulk-research: invalid phase transition to P0');
}
const probeOpts = {
  schema: {
    type: 'object',
    required: ['webSearchAvailable', 'sourceUrls', 'notes'],
    properties: {
      webSearchAvailable: { type: 'boolean' },
      sourceUrls: { type: 'array', items: { type: 'string' } },
      notes: { type: 'string' },
    },
    additionalProperties: true,
  },
  phase: 'P0',
  label: 'web-probe',
};
if (model !== undefined) probeOpts.model = model;
if (provider !== undefined) probeOpts.provider = provider;
const probe = await agent(
  'You are the web-probe preflight agent. Run web_search and report whether real results were returned, listing the returned source URLs and any notes.',
  probeOpts
);
degraded = !(probe !== null && probe.webSearchAvailable === true);
manifest = {
  runId: runId,
  createdAt: new Date().toISOString(),
  projects: projects,
  preflight: {
    webSearch: probe !== null && probe.webSearchAvailable === true,
    probedAt: new Date().toISOString(),
  },
  phaseStatus: {
    P0: 'pending', P1: 'pending', P2: 'pending', P3: 'pending',
    P4: 'pending', P5: 'pending', P6: 'pending', P7: 'pending',
  },
  gapMarkers: [],
  escalations: [],
};
manifest = markPhaseComplete(manifest, 'P0');
lastPhase = 'P0';

// P0 intermediate-artifact persistence (§5.3 amendment 11): persist the initial manifest.
const p0Persist = await runAgent(
  'You are the docs-persister agent. Write the initial manifest to ' + paths.manifest + '. Use your write tool to create the file at the exact path with the exact content, then READ BACK the file. Return written: true on success and contentPreview = the first ~50 characters of the file you actually read back (empty if not written). Manifest: ' + JSON.stringify(manifest),
  {
    schema: {
      type: 'object',
      required: ['runId', 'written', 'contentPreview'],
      properties: { runId: { type: 'string' }, written: { type: 'boolean' }, contentPreview: { type: 'string' } },
      additionalProperties: true,
    },
    phase: 'P0',
    label: 'docs-persister',
  },
  null
);
if (p0Persist === null || p0Persist.written !== true || !p0Persist.contentPreview) {
  manifest.escalations.push({ topicId: null, reason: 'docs-persist-failed', detail: 'P0 docs-persister did not return a verified write of the initial manifest' });
}

// P1 — fill-in (persona fill-in).
phase('P1 — fill-in');
if (!validatePhaseTransition(lastPhase, 'P1')) {
  throw new Error('bulk-research: invalid phase transition to P1');
}
const fillIn = await runAgent(
  'You are the fill-in agent. Fill in the incomplete lines of the supplied notes, marking every injected fact with [[INJECTED: claim | confidence: low|medium|high]] while preserving the original text. Notes: ' + JSON.stringify(notes),
  {
    schema: {
      type: 'object',
      required: ['runId', 'filledNotes'],
      properties: { runId: { type: 'string' }, filledNotes: { type: 'string' } },
      additionalProperties: true,
    },
    phase: 'P1',
    label: 'fill-in',
  },
  null
);
if (fillIn === null) {
  manifest.escalations.push({ topicId: null, reason: 'child-return-null', detail: 'P1 fill-in returned null after retries; continuing with the raw input notes' });
}
const filledNotes = fillIn !== null && fillIn.filledNotes ? fillIn.filledNotes : notes;
const ledger = deriveInjectionsLedger(runId, filledNotes);
manifest = markPhaseComplete(manifest, 'P1');
lastPhase = 'P1';

// P1 intermediate-artifact persistence (§5.3 amendment 11): persist filled notes + ledger.
const p1Persist = await runAgent(
  'You are the docs-persister agent. Write the filled notes to ' + paths.filledNotes + ' and the injections ledger to ' + paths.injectionsLedger + '. Use your write tool to create each file at the exact path with the exact content, then READ BACK the file. Return written: true on success and contentPreview = the first ~50 characters of the file you actually read back (empty if not written). Filled notes: ' + JSON.stringify(filledNotes) + ' | Ledger: ' + JSON.stringify(ledger),
  {
    schema: {
      type: 'object',
      required: ['runId', 'written', 'contentPreview'],
      properties: { runId: { type: 'string' }, written: { type: 'boolean' }, contentPreview: { type: 'string' } },
      additionalProperties: true,
    },
    phase: 'P1',
    label: 'docs-persister',
  },
  null
);
if (p1Persist === null || p1Persist.written !== true || !p1Persist.contentPreview) {
  manifest.escalations.push({ topicId: null, reason: 'docs-persist-failed', detail: 'P1 docs-persister did not return a verified write of the filled notes and ledger' });
}

// P2 — topic-extract (persona topic-extractor).
phase('P2 — topic-extract');
if (!validatePhaseTransition(lastPhase, 'P2')) {
  throw new Error('bulk-research: invalid phase transition to P2');
}
const topicResult = await runAgent(
  'You are the topic-extractor agent. Extract the research topics from the supplied filled notes, honoring author-uncertainty markers (a trailing "(?)" flags the item as uncertain). Filled notes: ' + filledNotes,
  {
    schema: {
      type: 'object',
      required: ['runId', 'topics', 'uncertaintyCensus'],
      properties: {
        runId: { type: 'string' },
        topics: { type: 'array', items: { type: 'object', additionalProperties: true, properties: { id: { type: 'string' }, title: { type: 'string' }, keyword: { type: 'string' }, uncertainty: { type: 'boolean' } }, required: ['id', 'title'] } },
        uncertaintyCensus: { type: 'object' },
      },
      additionalProperties: true,
    },
    phase: 'P2',
    label: 'topic-extractor',
  },
  null
);
if (topicResult === null) {
  manifest.escalations.push({ topicId: null, reason: 'child-return-null', detail: 'P2 topic-extract returned null after retries; continuing with a single fallback topic' });
}
const topics = topicResult !== null && Array.isArray(topicResult.topics) ? topicResult.topics : [{ id: 'T1', title: slug, keyword: slug, uncertainty: false }];
manifest = markPhaseComplete(manifest, 'P2');
lastPhase = 'P2';

// P2 intermediate-artifact persistence (§5.3 amendment 11): persist topics.
const p2Persist = await runAgent(
  'You are the docs-persister agent. Write the extracted topics to ' + paths.topics + '. Use your write tool to create the file at the exact path with the exact content, then READ BACK the file. Return written: true on success and contentPreview = the first ~50 characters of the file you actually read back (empty if not written). Topics: ' + JSON.stringify(topics),
  {
    schema: {
      type: 'object',
      required: ['runId', 'written', 'contentPreview'],
      properties: { runId: { type: 'string' }, written: { type: 'boolean' }, contentPreview: { type: 'string' } },
      additionalProperties: true,
    },
    phase: 'P2',
    label: 'docs-persister',
  },
  null
);
if (p2Persist === null || p2Persist.written !== true || !p2Persist.contentPreview) {
  manifest.escalations.push({ topicId: null, reason: 'docs-persist-failed', detail: 'P2 docs-persister did not return a verified write of topics.json' });
}

// P3 — dependency-org (persona dependency-organizer).
phase('P3 — dependency-org');
if (!validatePhaseTransition(lastPhase, 'P3')) {
  throw new Error('bulk-research: invalid phase transition to P3');
}
const levelResult = await runAgent(
  'You are the dependency-organizer agent. Organize the topics into knowledge-dependency levels numbered from 1, recording any cycles and parking unlevelable topics. Topics: ' + JSON.stringify(topics),
  {
    schema: {
      type: 'object',
      required: ['runId', 'levels', 'parked'],
      properties: {
        runId: { type: 'string' },
        levels: { type: 'array', items: { type: 'object', additionalProperties: true, properties: { id: { type: 'string' }, title: { type: 'string' }, level: { type: 'integer' }, dependencies: { type: 'array', items: { type: 'string' } }, justification: { type: 'string' } }, required: ['id', 'title', 'level', 'dependencies'] } },
        parked: { type: 'array', items: { type: 'object', additionalProperties: true, properties: { id: { type: 'string' }, reason: { type: 'string', enum: ['cycle', 'unlevelable'] } }, required: ['id', 'reason'] } },
      },
      additionalProperties: true,
    },
    phase: 'P3',
    label: 'dependency-organizer',
  },
  null
);
if (levelResult === null) {
  manifest.escalations.push({ topicId: null, reason: 'child-return-null', detail: 'P3 dependency-org returned null after retries; continuing with a single level-1 fallback entry' });
}
const levelsArr = levelResult !== null && Array.isArray(levelResult.levels) ? levelResult.levels : [{ id: 'T1', title: slug, level: 1, dependencies: [] }];
const parked = levelResult !== null && Array.isArray(levelResult.parked) ? levelResult.parked : [];
const cycles = detectCycles(
  Object.fromEntries(levelsArr.map(function (l) { return [l.id, l.dependencies || []]; }))
);
manifest = markPhaseComplete(manifest, 'P3');
lastPhase = 'P3';

// P3 intermediate-artifact persistence (§5.3 amendment 11): persist levels (incl. parked + cycles).
const p3Persist = await runAgent(
  'You are the docs-persister agent. Write the level organization to ' + paths.levels + '. Use your write tool to create the file at the exact path with the exact content, then READ BACK the file. Return written: true on success and contentPreview = the first ~50 characters of the file you actually read back (empty if not written). Levels: ' + JSON.stringify({ levels: levelsArr, parked: parked, cycles: cycles }),
  {
    schema: {
      type: 'object',
      required: ['runId', 'written', 'contentPreview'],
      properties: { runId: { type: 'string' }, written: { type: 'boolean' }, contentPreview: { type: 'string' } },
      additionalProperties: true,
    },
    phase: 'P3',
    label: 'docs-persister',
  },
  null
);
if (p3Persist === null || p3Persist.written !== true || !p3Persist.contentPreview) {
  manifest.escalations.push({ topicId: null, reason: 'docs-persist-failed', detail: 'P3 docs-persister did not return a verified write of levels.json' });
}

// P4 — verify (persona verifier).
phase('P4 — verify');
if (!validatePhaseTransition(lastPhase, 'P4')) {
  throw new Error('bulk-research: invalid phase transition to P4');
}
const verifyResult = await runAgent(
  'You are the verifier agent. Verify every ledger entry exactly once with a resolution; VERIFIED requires a non-empty url. Ledger: ' + JSON.stringify(ledger),
  {
    schema: {
      type: 'object',
      required: ['runId', 'resolutions'],
      properties: { runId: { type: 'string' }, resolutions: { type: 'array', items: { type: 'object', additionalProperties: true, properties: { id: { type: 'string' }, state: { type: 'string', enum: ['VERIFIED', 'CORRECTED', 'UNVERIFIED-ESCALATED'] }, url: { type: 'string' }, correctedClaim: { type: 'string' } }, required: ['id', 'state'] } } },
      additionalProperties: true,
    },
    phase: 'P4',
    label: 'verifier',
  },
  null
);
if (verifyResult === null) {
  manifest.escalations.push({ topicId: null, reason: 'child-return-null', detail: 'P4 verify returned null after retries; resolving every ledger entry as UNVERIFIED-ESCALATED' });
}
const resolutions = verifyResult !== null && Array.isArray(verifyResult.resolutions) ? verifyResult.resolutions : ledger.entries.map(function (e) { return { id: e.id, state: 'UNVERIFIED-ESCALATED', url: null }; });
const census = verifyCensus(ledger, resolutions);
if (!census.ok) {
  manifest.escalations.push({ topicId: null, reason: 'census-failed', detail: census.errors.join('; ') });
}
manifest = markPhaseComplete(manifest, 'P4');
lastPhase = 'P4';

// P4 intermediate-artifact persistence (§5.3 amendment 11): persist verified notes + updated ledger.
const p4Persist = await runAgent(
  'You are the docs-persister agent. Write the verified notes to ' + paths.verifiedNotes + ' and the updated injections ledger to ' + paths.injectionsLedger + '. Use your write tool to create each file at the exact path with the exact content, then READ BACK the file. Return written: true on success and contentPreview = the first ~50 characters of the file you actually read back (empty if not written). Verified notes: ' + JSON.stringify(filledNotes) + ' | Resolutions: ' + JSON.stringify(resolutions) + ' | Ledger: ' + JSON.stringify(ledger),
  {
    schema: {
      type: 'object',
      required: ['runId', 'written', 'contentPreview'],
      properties: { runId: { type: 'string' }, written: { type: 'boolean' }, contentPreview: { type: 'string' } },
      additionalProperties: true,
    },
    phase: 'P4',
    label: 'docs-persister',
  },
  null
);
if (p4Persist === null || p4Persist.written !== true || !p4Persist.contentPreview) {
  manifest.escalations.push({ topicId: null, reason: 'docs-persist-failed', detail: 'P4 docs-persister did not return a verified write of the verified notes and ledger' });
}

// P5/P6 — research fan-out per level with the level barrier after each level.
phase('P5 — research fan-out');
phase('P6 — persist+ingest');
const levelNumbers = levelsArr
  .map(function (l) { return l.level; })
  .filter(function (n) { return typeof n === 'number'; })
  .filter(function (n, i, a) { return a.indexOf(n) === i; })
  .sort(function (a, b) { return a - b; });
for (let i = 0; i < levelNumbers.length; i++) {
  const levelNum = levelNumbers[i];
  const levelLabel = 'L' + levelNum;
  const p5Entry = 'P5:' + levelLabel;
  const p6Entry = 'P6:' + levelLabel;
  manifest.phaseStatus[p5Entry] = 'pending';
  manifest.phaseStatus[p6Entry] = 'pending';
  const levelTopics = levelsArr.filter(function (l) { return l.level === levelNum; });
  for (let j = 0; j < levelTopics.length; j++) {
    const topic = levelTopics[j];
    // Defensive topic-key resolution (§5.3 amendment): never serialize an undefined topic id.
    const topicKey = topic.id || topic.title || topic.keyword || String(j) || 'unknown';
    // P5: research-worker (per topic).
    const report = await runAgent(
      'You are the research-worker agent. Research the topic and produce a report with every required field, a sources[] list of at least 3 URLs, and residualInjectionMarkers exactly 0 (no unresolved injected markers). If the projects list is empty, set per-project-application-notes to the exact string N/A. Topic: ' + JSON.stringify(topic) + ' | Projects: ' + JSON.stringify(projects) + (degraded ? ' | Web search is unavailable; produce the report from knowledge only.' : ''),
      {
        schema: {
          type: 'object',
          required: ['runId', 'topicId', 'topicTitle', 'summary', 'state-of-the-art', 'key-concepts-glossary', 'implementation-guide', 'per-project-application-notes', 'sources', 'residualInjectionMarkers', 'completeness'],
          properties: {
            runId: { type: 'string' },
            topicId: { type: 'string' },
            topicTitle: { type: 'string' },
            summary: { type: 'string' },
            'state-of-the-art': { type: 'string' },
            'key-concepts-glossary': { type: 'string' },
            'implementation-guide': { type: 'string' },
            'per-project-application-notes': { type: 'string' },
            sources: { type: 'array', items: { type: 'string' } },
            residualInjectionMarkers: { type: 'integer' },
            completeness: { type: 'string' },
          },
          additionalProperties: true,
        },
        phase: 'P5',
        label: 'research-worker',
      },
      'residualInjectionMarkers must be 0'
    );
    let completeness = 'failed';
    if (report !== null && report.residualInjectionMarkers === 0) {
      completeness = recomputeCompleteness(report, projects.length);
      if (completeness !== 'complete') {
        manifest.gapMarkers.push({ topicId: topicKey, reason: completeness === 'thin' ? 'thin' : 'failed-after-retries', detail: 'report classified ' + completeness });
        if (completeness === 'failed') {
          manifest.escalations.push({ topicId: topicKey, reason: 'failed-after-retries', detail: 'report classified failed' });
        }
      }
      // P6: docs-persister write (real paths, §5.3 amendment 5).
      const persisted = await runAgent(
        'You are the docs-persister agent. Write the report document to ' + paths.reportsDir + (report && report.topicId ? report.topicId : topicKey) + '.md' + ' and the JSON twin to ' + paths.reportsDir + (report && report.topicId ? report.topicId : topicKey) + '.json' + '. Use your write tool to create each file at the exact path with the exact content, then READ BACK the file. Return written: true on success and contentPreview = the first ~50 characters of the file you actually read back (empty if not written). Report: ' + JSON.stringify({ report: report, completeness: completeness }),
        {
          schema: {
            type: 'object',
            required: ['runId', 'topicId', 'written', 'contentPreview'],
            properties: { runId: { type: 'string' }, topicId: { type: 'string' }, written: { type: 'boolean' }, contentPreview: { type: 'string' } },
            additionalProperties: true,
          },
          phase: 'P6',
          label: 'docs-persister',
        },
        null
      );
      if (persisted !== null && persisted.written === true && persisted.contentPreview) {
        manifest.phaseStatus[p6Entry] = 'complete';
      } else {
        manifest.phaseStatus[p6Entry] = 'blocked';
        manifest.escalations.push({ topicId: topicKey, reason: 'docs-persist-failed', detail: 'docs-persister did not return a verified write (written:true with a non-empty contentPreview read-back) after retries' });
      }
    } else {
      // P5 research failed (null or residual markers nonzero) → fail-soft gap marker.
      manifest.gapMarkers.push({ topicId: topicKey, reason: 'failed-after-retries', detail: 'research report failed after retries' });
      manifest.escalations.push({ topicId: topicKey, reason: 'failed-after-retries', detail: 'research report failed after retries' });
      manifest.phaseStatus[p6Entry] = 'complete';
    }
    // P6: rag-ingester ingest (fail-soft, never blocks the barrier).
    const ingest = await runAgent(
      'You are the rag-ingester agent. Attempt to ingest the report document via bash+CLI and return the command, exitCode, success flag, and stderr. Report path: ' + paths.reportsDir + topic.id + '.md',
      {
        schema: {
          type: 'object',
          required: ['runId', 'topicId', 'command', 'exitCode', 'success', 'stderr'],
          properties: {
            runId: { type: 'string' },
            topicId: { type: 'string' },
            command: { type: 'string' },
            exitCode: { type: 'integer' },
            success: { type: 'boolean' },
            stderr: { type: 'string' },
          },
          additionalProperties: true,
        },
        phase: 'P6',
        label: 'rag-ingester',
      },
      null
    );
    const logLine = buildIngestLogLine({
      runId: runId,
      topicId: topicKey,
      level: levelNum,
      attemptedAt: new Date().toISOString(),
      command: ingest !== null ? ingest.command : '',
      exitCode: ingest !== null ? ingest.exitCode : -1,
      success: ingest !== null && ingest.success === true,
      stderr: ingest !== null ? ingest.stderr : '',
    });
    const ingestLogOpts = {
      schema: {
        type: 'object',
        required: ['runId', 'topicId', 'written', 'contentPreview'],
        properties: { runId: { type: 'string' }, topicId: { type: 'string' }, written: { type: 'boolean' }, contentPreview: { type: 'string' } },
        additionalProperties: true,
      },
      phase: 'P6',
      label: 'docs-persister',
    };
    if (model !== undefined) ingestLogOpts.model = model;
    if (provider !== undefined) ingestLogOpts.provider = provider;
    await agent(
      'You are the docs-persister agent. Append this ingest attempt to ' + paths.ingestLog + '. Line: ' + JSON.stringify(logLine),
      ingestLogOpts
    );
  }
  // Level barrier for this level passed (research + persist + ingest sequenced above).
  manifest.phaseStatus[p5Entry] = 'complete';
  if (manifest.phaseStatus[p6Entry] !== 'blocked') {
    manifest.phaseStatus[p6Entry] = 'complete';
  }
}
manifest = markPhaseComplete(manifest, 'P5');
manifest = markPhaseComplete(manifest, 'P6');
lastPhase = 'P6';

// P7 — summary+census (persona run-summarizer).
phase('P7 — summary');
if (!validatePhaseTransition(lastPhase, 'P7')) {
  throw new Error('bulk-research: invalid phase transition to P7');
}
const summaryResult = await runAgent(
  'You are the run-summarizer agent. Write run-summary.md to ' + paths.runSummary + ' (manifest at ' + paths.manifest + ') recording the run-id, degraded posture, completeness, gap markers, and level barrier outcomes. Use your write tool to create the file at the exact path with the exact content, then READ BACK the file. Return summaryPath = the exact path and contentPreview = the first ~50 characters of the file you actually read back (empty if not written). Manifest: ' + JSON.stringify(manifest),
  {
    schema: {
      type: 'object',
      required: ['runId', 'summaryPath', 'contentPreview'],
      properties: { runId: { type: 'string' }, summaryPath: { type: 'string' }, contentPreview: { type: 'string' } },
      additionalProperties: true,
    },
    phase: 'P7',
    label: 'run-summarizer',
  },
  null
);
const summaryPath = summaryResult !== null && summaryResult.summaryPath ? summaryResult.summaryPath : paths.runSummary;
if (summaryResult !== null && summaryResult.summaryPath && summaryResult.contentPreview) {
  manifest = markPhaseComplete(manifest, 'P7');
} else {
  manifest.escalations.push({ topicId: null, reason: 'summary-unverified', detail: 'run-summarizer did not return a non-empty contentPreview read-back confirmation; P7 not marked complete' });
}
lastPhase = 'P7';

// P7 intermediate-artifact persistence (§5.3 amendment 11): persist the FINAL manifest after the run-summarizer.
const p7Persist = await runAgent(
  'You are the docs-persister agent. Write the final manifest to ' + paths.manifest + '. Use your write tool to create the file at the exact path with the exact content, then READ BACK the file. Return written: true on success and contentPreview = the first ~50 characters of the file you actually read back (empty if not written). Final manifest: ' + JSON.stringify(manifest),
  {
    schema: {
      type: 'object',
      required: ['runId', 'written', 'contentPreview'],
      properties: { runId: { type: 'string' }, written: { type: 'boolean' }, contentPreview: { type: 'string' } },
      additionalProperties: true,
    },
    phase: 'P7',
    label: 'docs-persister',
  },
  null
);
if (p7Persist === null || p7Persist.written !== true || !p7Persist.contentPreview) {
  manifest.escalations.push({ topicId: null, reason: 'docs-persist-failed', detail: 'P7 docs-persister did not return a verified write of the final manifest' });
}

return { runId: runId, manifest: manifest, summaryPath: summaryPath, degraded: degraded };
