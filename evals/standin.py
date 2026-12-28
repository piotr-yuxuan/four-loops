"""A stand-in for the model, on this machine, which costs nothing.

It speaks the model's API as far as Claude Code needs it, and answers each request with the next step of a plan: a call of a tool,
`{"tool": "Bash", "input": {...}}`, several of these at once, `{"calls": [...]}`, some words, `{"text": "..."}`, or a refusal,
`{"refused": "..."}`, which ends the session as a limit does. `{"count": "..."}` answers how often the request holds these words, which tells
what the agent was given. A step with `"tokens": N` says that the conversation held so many when it came, at which Claude Code compacts it: the
stand-in then gives SUMMARY, and goes on with the plan. A plan is that of one run of Claude Code, whatever its conversation holds from before.
Once it has ended, it says so.
"""

import contextlib
import json
import secrets
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

SUMMARY = "<summary>What was said before, in short.</summary>"
ASKED_TO_SUM_UP = "a <summary> block"  # with which Claude Code asks for a summary, in the last words of the user
ENDED = {"text": "The plan has ended."}


def events(step, model):
    """What the API streams for one step. Its names are new each time: a session that goes on in another run would take an old one for the same."""
    name = secrets.token_hex(4)
    calls = step.get("calls") or ([step] if "tool" in step else [])
    blocks = [({"type": "tool_use", "id": f"toolu_{name}{at}", "name": call["tool"], "input": {}},
               {"type": "input_json_delta", "partial_json": json.dumps(call["input"])}) for at, call in enumerate(calls)]
    message = {"id": f"msg_{name}", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None,
               "stop_sequence": None, "usage": {"input_tokens": step.get("tokens", 1), "output_tokens": 1}}
    yield {"type": "message_start", "message": message}
    for at, (block, delta) in enumerate(blocks or [({"type": "text", "text": ""}, {"type": "text_delta", "text": step["text"]})]):
        yield {"type": "content_block_start", "index": at, "content_block": block}
        yield {"type": "content_block_delta", "index": at, "delta": delta}
        yield {"type": "content_block_stop", "index": at}
    stop = {"stop_reason": "tool_use" if blocks else "end_turn", "stop_sequence": None}
    yield {"type": "message_delta", "delta": stop, "usage": {"output_tokens": 1}}
    yield {"type": "message_stop"}


@contextlib.contextmanager
def answering(plan, tools=True):
    """Answers with these steps for as long as the block lasts, and gives the address to send requests to. Where the agent has `tools`, a request
    without any is no turn of it."""
    # The replies that the conversation held first, or since it was compacted; the steps given until then; and the step given last.
    done = {"before": None, "reached": 0, "last": -1}

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def answer(self, status, kind, body):
            self.send_response(status)
            self.send_header("content-type", kind)
            self.send_header("content-length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            asked = json.loads(self.rfile.read(int(self.headers["content-length"])))
            if "count_tokens" in self.path:
                return self.answer(200, "application/json", b'{"input_tokens": 1}')
            # The replies that the conversation holds already say which step comes next.
            replies = sum(message["role"] == "assistant" for message in asked["messages"])
            if ASKED_TO_SUM_UP in str([message["content"] for message in asked["messages"] if message["role"] == "user"][-1]):
                done.update(before=None, reached=done["last"] + 1)
                number, step = done["last"], {"text": SUMMARY}
            elif asked.get("tools") or not tools:
                done["before"] = replies if done["before"] is None else done["before"]
                number = done["last"] = done["reached"] + replies - done["before"]
                step = plan[number] if number < len(plan) else ENDED
            else:
                number, step = replies, ENDED
            if "count" in step:
                step = {"text": f"{json.dumps(asked, ensure_ascii=False).count(step['count'])} times"}
            if "refused" in step:
                error = {"type": "error", "error": {"type": "invalid_request_error", "message": step["refused"]}}
                return self.answer(400, "application/json", json.dumps(error).encode())
            lines = (f"event: {event['type']}\ndata: {json.dumps(event)}\n\n" for event in events(step, asked["model"]))
            return self.answer(200, "text/event-stream", "".join(lines).encode())

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        yield f"http://127.0.0.1:{server.server_port}"
    finally:
        server.shutdown()
        server.server_close()
