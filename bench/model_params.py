"""Request settings each model accepts, in one place for every live benchmark.

Newer Claude models refuse sampling settings and always reason: sending `temperature`, switching
reasoning off, or leaving little room for output makes the call fail or stop half way.
"""
from __future__ import annotations

import re
from typing import Any, Dict, Optional, Tuple

# First version of each family that refuses `temperature`, `top_p` and `top_k`.
_NO_SAMPLING = {"opus": (4, 7), "sonnet": (5, 0), "haiku": (5, 5), "fable": (5, 0), "mythos": (5, 0)}
# First version of each family whose reasoning cannot be switched off.
_ALWAYS_REASONS = {"opus": (5, 5), "sonnet": (5, 5), "fable": (5, 0), "mythos": (5, 0)}
# Reasoning counts as output, so small limits cut the answer off.
_MIN_OUTPUT = 16_000


def claude_version(model: str) -> Optional[Tuple[str, Tuple[int, int]]]:
    """`("opus", (5, 6))` for `anthropic/claude-opus-5.6`; `None` for models of other makers."""
    m = re.search(r"claude-(opus|sonnet|haiku|fable|mythos)-(\d+)(?:[.-](\d{1,2}))?(?!\d)", model)
    return (m[1], (int(m[2]), int(m[3] or 0))) if m else None


def fit_request(payload: Dict[str, Any]) -> Dict[str, Any]:
    """A copy of a chat request without the settings its model would refuse."""
    out = dict(payload)
    found = claude_version(str(out.get("model", "")))
    if not found:
        return out
    family, version = found
    if version >= _NO_SAMPLING[family]:
        for key in ("temperature", "top_p", "top_k"):
            out.pop(key, None)
    if version >= _ALWAYS_REASONS.get(family, (99, 0)):
        if (out.get("reasoning") or {}).get("enabled") is False:
            out["reasoning"] = {"effort": "low"}
        out["max_tokens"] = max(int(out.get("max_tokens") or 0), _MIN_OUTPUT)
    return out


if __name__ == "__main__":
    ask = {"temperature": 0.0, "max_tokens": 2048, "reasoning": {"enabled": False}}
    new = fit_request({**ask, "model": "anthropic/claude-opus-5.6"})
    assert new == {"model": "anthropic/claude-opus-5.6", "max_tokens": 16_000, "reasoning": {"effort": "low"}}, new
    for other in ("google/gemini-4-neon", "anthropic/claude-haiku-4.5", "openai/gpt-6.2-sol"):
        same = {**ask, "model": other}
        assert fit_request(same) == same, other
    assert "temperature" not in fit_request({**ask, "model": "anthropic/claude-haiku-5.5"})
    assert claude_version("claude-opus-5-6") == ("opus", (5, 6))
    print("OK model_params")
