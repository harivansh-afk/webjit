#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["browser-use==0.13.14"]
# ///
"""Browser Use arm: one task per process, attached user Chrome, ChatAnthropic.

Usage: uv run --script browseruse_arm.py '<json config>'
Config: {goal, model, max_steps, timeout_s, cdp_url, out}. Secrets come from the
environment only (ANTHROPIC_BASE_URL, ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY).
Writes one JSON object to `out`; library logging goes to stderr.
"""

import asyncio
import contextlib
import json
import os
import sys
import time

# Keep the package offline except for the model gateway and the task sites.
os.environ.setdefault("ANONYMIZED_TELEMETRY", "false")
os.environ.setdefault("BROWSER_USE_CLOUD_SYNC", "false")
os.environ.setdefault("BROWSER_USE_CLOUD_HINTS", "false")
os.environ.setdefault("BROWSER_USE_LOGGING_LEVEL", "warning")

VERSION = "0.13.14"


async def run(config):
    from browser_use import Agent, Browser, ChatAnthropic

    class GatewayChatAnthropic(ChatAnthropic):
        """The bench gateway rejects forced tool_choice (type tool/any) for this model
        family; browser-use already has an auto-choice path for its newest models."""

        def _requires_auto_tool_choice(self) -> bool:
            return True

    api_key = os.environ.get("ANTHROPIC_API_KEY")
    auth = (
        {"api_key": api_key}
        if api_key
        else {"auth_token": os.environ["ANTHROPIC_AUTH_TOKEN"]}
    )
    # No SDK retries so model call counts stay literal, as in the other arms.
    llm = GatewayChatAnthropic(
        model=config["model"],
        base_url=os.environ.get("ANTHROPIC_BASE_URL"),
        max_retries=0,
        timeout=180,
        **auth,
    )
    original_tabs = set()

    class BenchmarkBrowser(Browser):
        async def get_tabs(self):
            return [
                tab
                for tab in await super().get_tabs()
                if tab.target_id not in original_tabs
            ]

    browser = BenchmarkBrowser(cdp_url=config["cdp_url"], keep_alive=True)
    await browser.start()
    original_tabs.update(p._target_id for p in await browser.get_pages())
    page = await browser.new_page("about:blank")
    from browser_use.browser.events import SwitchTabEvent

    await browser.event_bus.dispatch(SwitchTabEvent(target_id=page._target_id))
    # The judge is an extra model call that grades the run; it is not part of the task.
    agent = Agent(
        task=config["goal"]
        + "\nUse only the newly opened blank tab and tabs you create. Do not inspect, switch to, or close pre-existing user tabs. Start on the named website; do not use Google Search.",
        llm=llm,
        browser=browser,
        use_judge=False,
        calculate_cost=False,
    )
    result = {"version": VERSION, "completed": False, "answer": "", "model_calls": 0}
    started = time.perf_counter()
    history = None
    try:
        history = await asyncio.wait_for(
            agent.run(max_steps=config["max_steps"]), timeout=config["timeout_s"]
        )
    except TimeoutError:
        result["error"] = f"timeout after {config['timeout_s']} s"
        agent.stop()
        history = agent.history
    except Exception as exc:  # noqa: BLE001 - report the failure in the row
        result["error"] = f"{type(exc).__name__}: {exc}"
        history = getattr(agent, "history", None)
    finally:
        result["wall_s"] = time.perf_counter() - started
        cleanup_started = time.perf_counter()
        with contextlib.suppress(Exception):
            for opened in await browser.get_pages():
                if opened._target_id not in original_tabs:
                    await browser.close_page(opened)
            await browser.stop()
            await agent.close()
        result["cleanup_s"] = time.perf_counter() - cleanup_started
    if history is not None:
        usage = getattr(history, "usage", None)
        if usage is None:
            try:
                usage = await agent.token_cost_service.get_usage_summary()
            except Exception:  # noqa: BLE001
                usage = None
        result["completed"] = bool(history.is_done())
        result["agent_success"] = history.is_successful()
        result["answer"] = history.final_result() or ""
        result["steps"] = history.number_of_steps()
        result["actions"] = history.action_names()
        result["action_history"] = [
            json.dumps(a, default=str) for a in history.model_actions()
        ]
        # browser-use does not expose a comparable environment-time counter.
        result["env_ms"] = None
        result["urls"] = [u for u in history.urls() if u]
        result["errors"] = [e for e in history.errors() if e]
        if usage is not None:
            result["usage"] = usage.model_dump()
            result["model_calls"] = usage.entry_count
            # Match the harness: input tokens include cache reads and cache creation.
            # browser-use's prompt_tokens already include cache reads.
            result["input_tokens"] = (
                usage.total_prompt_tokens + usage.total_prompt_cache_creation_tokens
            )
            result["output_tokens"] = usage.total_completion_tokens
        else:
            result["model_calls"] = history.number_of_steps()
    return result


def main():
    config = json.loads(sys.argv[1])
    try:
        result = asyncio.run(run(config))
    except Exception as exc:  # noqa: BLE001 - even a setup failure yields a row
        result = {
            "version": VERSION,
            "completed": False,
            "answer": "",
            "model_calls": 0,
            "error": f"{type(exc).__name__}: {exc}",
        }
    with open(config["out"], "w") as stream:
        stream.write(json.dumps(result, ensure_ascii=False, default=str) + "\n")


if __name__ == "__main__":
    main()
