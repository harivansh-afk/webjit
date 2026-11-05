# The architecture to beat state of the art

Written 2026-11-03 after the overnight runs. Assumes no resource limit: training
a model from scratch, renting a cluster, crawling the web with our own browser are
all allowed. The test for every piece is still measured speed and accuracy on real
sites.

## What we know after one night of measurement

- The browser is near its floor. Owned patched Chromium with trusted hidden-tab
  actions and a native stability wait spends about 5 s per task, most of it the
  site's own load time. Protocol work is done (fused act saved 1 ms).
- The model is the cost. Every call is about 3 s. We make 5 to 6 per task because
  the model will not write reads and returns for pages it has not seen, and because
  it is also the only thing deciding whether a step worked.
- Verification is what bought accuracy. Requiring proof per requirement tripled the
  strict-judge pass rate. But the proof is still the same model asserting its own
  success; the only independent check is the offline judge.
- Variance is larger than any change we measured: judge-B pass in both of two
  repeats 41%, in at least one 74%. The system can do three quarters of the Easy
  split; it does not do the same three quarters twice.
- Nobody has the accuracy of the screenshot agents (83 to 90% on Easy) at the cost
  of the small-model agents (22 s medians). Both camps are model-centric. The
  browser, the site, and the history of runs are treated as inputs, not as assets.

## The thesis

Treat the web as something to be mapped and verified, not re-read from scratch
every time. Four assets, each one compounding:

1. **A trusted browser we control** (have). Hidden parallel tabs, native settle,
   renderer-side actions, incremental builds in two minutes.
2. **An atlas of sites**: per-origin page schemas (what the search page, results
   page, detail page expose, URL templates, which filters exist and how they are
   applied), built by crawling with our own browser and refined by every run.
3. **A typed verifier**: a model that answers "is this the results page", "is
   requirement r2 proven by this read", "did the filter apply", "is this content
   still loading", in a few hundred milliseconds, from text or a screenshot,
   independent of the planner. OpenAI's Decisions API is this today; our own
   classifier trained on our judge labels is this tomorrow.
4. **A policy trained on our own trajectories**: a small model that writes webjit
   programs or picks the next action, distilled from the big planner's judged runs
   on the atlas. Local, sub-second.

The planner (a frontier model) is then used once per unseen site, and less over
time. Everything else is memory, verification and execution.

## How a task runs in that design

1. Goal arrives. Registry: a proven program for this goal replays with zero
   calls. Atlas: the origin's schemas are attached to the brief.
2. Prerender the site while the planner (or policy) writes the whole program,
   including reads and the return for pages not yet loaded, because the atlas
   says what they look like.
3. The executor runs it on hidden tabs, in parallel where the program reads
   several candidate pages. After each step the verifier answers typed questions:
   page identity, readiness, requirement proofs. One request can carry all the
   program's questions.
4. If a step fails verification, the policy (not the planner) picks the next
   action from the executor's ranked candidates: a choice question over 20
   elements, not a generation. The planner is only re-entered when the policy's
   confidence is low twice in a row.
5. The return passes only when the verifier, not the writer, says every
   requirement is proven. Registry records the program; atlas records the page
   schemas seen; the trajectory with its labels joins the training set.

Projected per task: unseen site about 11 s (one planner call, a few verifier
calls, page loads), seen site about 5 s (loads only). Accuracy rises because
verification is independent and because programs stop reading loading shells.

## Where the Decisions-style model fits, precisely

| slot | question type | replaces | why it matters |
|---|---|---|---|
| readiness | predicate on page text or screenshot: "is this content fully loaded" | heuristic settle caps | ends the fast-settle vs accuracy trade; the browser can return early and the verifier catches a shell |
| page identity | choice over atlas page types | expect-url and expect-text guards the planner wrote | guards become learned, not hand-written per program |
| requirement proof | predicate per `require` line against the reads | the planner's own `proved` citation | an independent judge at runtime; this is judge B moved inside the loop |
| action selection | choice over the executor's ranked candidates | a 3 s re-entry generation | 0.3 s steps on unseen pages; the step-agent's accuracy at a tenth of its latency |
| best-of-N | score over N candidate programs or answers | nothing today | lets us trade parallel tabs for latency: run 4 hypotheses, keep the one that verifies |
| routing | choice: needs vision / bot wall / out of scope | regex blocked-detection | fewer wasted calls on ineligible tasks |
| eval judge | predicate with images | Opus judge at 30 s per task | three repeats become affordable; variance gets measured instead of guessed |

Caveats: no OpenAI key on this machine today; absolute latency is not published,
only "10x faster"; the model cannot act or generate, so it never replaces the
planner for an unseen site. It is the verifier and chooser, which is the slot we
have been filling with the most expensive model in the loop.

## What we would train ourselves, in order

1. **Verifier classifier** (weeks, cheap). Inputs: page state, requirement text,
   read values, optionally a screenshot. Labels: our judge verdicts plus the
   Decisions model's answers on the same evidence. A few hundred million
   parameters, runs on Spark in tens of milliseconds. Removes the external
   dependency and the per-call cost for the most frequent question in the loop.
2. **Policy model** (months). Inputs: goal, brief with atlas schemas, values read so
   far. Output: a webjit program or a next statement. Data: the data engine below.
   Start from an open 7 to 14B base, fine-tune on Spark; from-scratch only if the
   data engine produces enough tokens to justify it. This is what makes seen sites
   zero-planner and unseen sites one-planner-at-most.
3. **Web world model** (the moonshot). Predict the next page's typed state from
   (current state, action). Data: every click on every crawled site is a labelled
   transition; the browser we own collects them for free. Uses: one-shot planning
   for pages never loaded, a simulator for training the policy without touching
   live sites, and a prior for the verifier. Nobody has this. It is the thing that
   would make the planner write a correct whole program for a site it has never
   seen, which is the one-shot gap in its purest form.

## The data engine

The reason we can train anything is that we own the browser and the judge:

- Crawl: top sites by category with the owned browser, hidden tabs, atlas
  extraction per page (schemas, forms, filters, URL templates).
- Synthesize goals per site from the atlas (search for X with filter Y, read Z
  from the detail page), the way Online-Mind2Web tasks are written.
- Solve with the frontier planner on the live site, verify with the judge and
  the verifier, keep passing trajectories and the failing ones with their labels.
- Replay with the policy, compare, retrain. Every run on a user's task joins the
  same set with its proof labels.

At a few thousand tasks per hour per Spark with hidden tabs, this is a million
labelled trajectories in a month, which is the scale the small-model vendors
trained on.

## What would beat state of the art, and when

- **Accuracy above the screenshot agents** comes from independent verification
  plus the atlas: fewer answers from loading shells, fewer skipped filters, and
  proofs the writer cannot fake. The text-only ceiling is lifted by giving the
  verifier screenshots for the questions that need them, without paying for a
  vision planner at every step.
- **Speed below the small-model agents** comes from zero-planner runs on seen
  sites, one-planner runs on unseen sites, verifier steps at 0.3 s, and parallel
  tabs for breadth. The browser side is already there.
- **Consistency** comes from memory: a task solved once is a deterministic
  program with proofs, not a fresh improvisation.

Order of work, each step measured on the Easy split with three repeats:

1. Verifier in the loop (Decisions API or a stand-in) for readiness and
   requirement proofs. Expected: judge B up, re-entries down, no speed loss.
2. Action selection by choice over ranked candidates for re-entries. Expected:
   calls two to six drop from 3 s to 0.3 s; Easy median from 28 s to about 13 s.
3. Atlas from the 83 Easy sites, then one-shot programs on seen sites. Expected:
   calls to one on those sites.
4. Data engine and the verifier classifier, then the policy model.
5. World model research track alongside.

## What this is not

Not a bigger brief (measured not to help). Not a faster settle on its own
(measured to lose accuracy twice). Not protocol work. Not a vision agent at every
step. Not "more calls to a better model": the Easy split at 83 to 90% is reachable
by Operator-class agents today at a cost no one will pay per task, and that cost
is what this design removes.
