// Stagehand arm: one task per process, attached or local headful Chromium, Anthropic provider.
// Usage: node stagehand_arm.ts '<json config>'   (bun hangs in Stagehand's CDP setup)
// Config: {goal, model, max_steps, timeout_ms, chromium, chromium_args, out}. Secrets come from the
// environment only (ANTHROPIC_BASE_URL, ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY).
// Writes one JSON object to `out`; all Stagehand logging goes to stderr.
import { Stagehand } from "@browserbasehq/stagehand";
import { writeFileSync } from "node:fs";

type Config = {
  goal: string;
  model: string;
  max_steps: number;
  timeout_ms: number;
  cdp_url?: string;
  profile?: string;
  chromium?: string;
  chromium_args?: string[];
  out: string;
};

type WireCall = {
  input_tokens: number;
  cache_read_input_tokens: number;
  cache_creation_input_tokens: number;
  output_tokens: number;
  status: number;
  ms: number;
};

const config: Config = JSON.parse(process.argv[2] ?? "{}");
const token = process.env.ANTHROPIC_API_KEY || process.env.ANTHROPIC_AUTH_TOKEN;
const baseURL = process.env.ANTHROPIC_BASE_URL
  ? process.env.ANTHROPIC_BASE_URL.replace(/\/+$/, "") + "/v1"
  : undefined;
if (!token) throw new Error("set ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY");

// Literal model-call accounting from the wire, independent of Stagehand's own summary:
// every request to /messages counts once; usage comes from the JSON body or the SSE
// message_start/message_delta events. Cache creation tokens are only visible here.
const calls: WireCall[] = [];
const realFetch = globalThis.fetch;
globalThis.fetch = (async (input: any, init?: any) => {
  const url = typeof input === "string" ? input : input?.url ?? String(input);
  if (!/\/messages(\?|$)/.test(url)) return realFetch(input, init);
  const start = performance.now();
  const response = await realFetch(input, init);
  const call: WireCall = {
    input_tokens: 0,
    cache_read_input_tokens: 0,
    cache_creation_input_tokens: 0,
    output_tokens: 0,
    status: response.status,
    ms: 0,
  };
  calls.push(call);
  const clone = response.clone();
  void clone
    .text()
    .then((body) => {
      call.ms = performance.now() - start;
      const apply = (usage: any) => {
        if (!usage) return;
        if (usage.input_tokens != null) call.input_tokens = usage.input_tokens;
        if (usage.cache_read_input_tokens != null)
          call.cache_read_input_tokens = usage.cache_read_input_tokens;
        if (usage.cache_creation_input_tokens != null)
          call.cache_creation_input_tokens = usage.cache_creation_input_tokens;
        if (usage.output_tokens != null) call.output_tokens = usage.output_tokens;
      };
      if ((response.headers.get("content-type") ?? "").includes("text/event-stream")) {
        for (const line of body.split("\n")) {
          if (!line.startsWith("data:")) continue;
          try {
            const event = JSON.parse(line.slice(5));
            if (event.type === "message_start") apply(event.message?.usage);
            else if (event.type === "message_delta") apply(event.usage);
          } catch {}
        }
      } else {
        try {
          apply(JSON.parse(body).usage);
        } catch {}
      }
    })
    .catch(() => {});
  return response;
}) as typeof fetch;

const logs: string[] = [];
const logger = (line: any) => {
  const text = `[stagehand ${line.category ?? ""}] ${line.message ?? ""}`;
  logs.push(text);
  process.stderr.write(text + "\n");
};

const modelConfig = { modelName: `anthropic/${config.model}`, apiKey: token, baseURL };
const result: Record<string, unknown> = {
  version: "3.7.3",
  completed: false,
  answer: "",
  model_calls: 0,
  wire_calls: calls,
};
const started = performance.now();
let stagehand: Stagehand | undefined;
try {
  // Stagehand 3 expects a WebSocket endpoint; WEBJIT_CDP is an HTTP discovery URL.
  let cdpUrl = config.cdp_url;
  if (cdpUrl?.startsWith("http")) {
    const response = await realFetch(cdpUrl.replace(/\/+$/, "") + "/json/version");
    if (!response.ok) throw new Error(`CDP discovery returned ${response.status}`);
    cdpUrl = (await response.json()).webSocketDebuggerUrl;
  }
  stagehand = new Stagehand({
    env: "LOCAL",
    localBrowserLaunchOptions: {
      headless: false,
      ...(cdpUrl ? { cdpUrl } : {}),
      ...(config.profile ? { userDataDir: config.profile, preserveUserDataDir: true } : {}),
      ...(config.chromium ? { executablePath: config.chromium } : {}),
      ...(config.chromium_args ? { args: config.chromium_args } : {}),
    },
    model: modelConfig,
    disablePino: true,
    verbose: 0,
    logger,
  });
  await stagehand.init();
  const page = await stagehand.context.newPage();
  const agent = stagehand.agent({ model: modelConfig });
  let timer: ReturnType<typeof setTimeout> | undefined;
  const timeout = new Promise<never>((_, reject) => {
    timer = setTimeout(
      () => reject(new Error(`timeout after ${config.timeout_ms} ms`)),
      config.timeout_ms,
    );
  });
  try {
    const run = await Promise.race([
      agent.execute({ instruction: config.goal, maxSteps: config.max_steps, page }),
      timeout,
    ]);
    result.completed = Boolean(run.completed);
    result.agent_success = Boolean(run.success);
    result.answer = run.message ?? "";
    result.usage = run.usage ?? null;
    result.actions = (run.actions ?? []).map((a) => {
      // Keep tool arguments (URL, selector, text, keys), excluding reasoning and
      // page outputs. The OMW action-history judge must see what was attempted.
      const { reasoning, pageText, result, output, ...action } = a;
      return action;
    });
    result.steps = (run.actions ?? []).length;
  } finally {
    if (timer) clearTimeout(timer);
  }
} catch (error: any) {
  result.error = `${error?.name ?? "Error"}: ${error?.message ?? error}`;
} finally {
  result.wall_s = (performance.now() - started) / 1000;
  // Let in-flight body readers finish so wire usage is complete.
  await new Promise((resolve) => setTimeout(resolve, 50));
  result.model_calls = calls.length;
  result.model_ms = calls.reduce((sum, c) => sum + c.ms, 0);
  result.input_tokens = calls.reduce(
    (sum, c) => sum + c.input_tokens + c.cache_read_input_tokens + c.cache_creation_input_tokens,
    0,
  );
  result.output_tokens = calls.reduce((sum, c) => sum + c.output_tokens, 0);
  result.logs = logs.slice(-200);
  writeFileSync(config.out, JSON.stringify(result) + "\n");
  try {
    await stagehand?.close();
  } catch {}
  process.exit(0);
}
