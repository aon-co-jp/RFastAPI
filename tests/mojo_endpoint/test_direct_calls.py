"""Direct calls must match the signature used by FastAPI."""
import inspect

import pytest

from rfastapi import mojo_endpoint


def test_python_signature():
    # Required arguments move first in the signature, but the original order
    # still matters when forwarding positional arguments to the handler.
    endpoint = mojo_endpoint(lambda a, b: a - b, {"a": (int, 10), "b": int})
    assert endpoint(b=4) == 6
    assert endpoint(4, 11) == 7
    with pytest.raises(TypeError):
        endpoint()
    with pytest.raises(TypeError):
        endpoint(b=4, extra=True)


def test_mojo_signature():
    handlers = pytest.importorskip("rfastapi_handlers")
    endpoint = mojo_endpoint(handlers.fib, {"n": (int, 10)}, runtime="mojo")
    assert endpoint() == 55
    assert endpoint(7) == 13


def test_rmojo_signature():
    pytest.importorskip("rmojo_py")
    source = "def square(x: int) -> int:\n    return x * x\n"
    endpoint = mojo_endpoint(None, {"x": (int, 4)}, runtime="rmojo",
                             source=source, func="square")
    assert endpoint() == 16
    assert endpoint(9) == 81


def test_response_injection_does_not_hide_a_user_argument():
    fastapi = pytest.importorskip("fastapi")
    endpoint = mojo_endpoint(lambda n: n + 1, {"_mf_response": int})
    response = fastapi.Response()
    name, = [p.name for p in inspect.signature(endpoint).parameters.values()
             if p.annotation is fastapi.Response]
    assert endpoint(_mf_response=1, **{name: response}) == 2
    assert response.headers["x-rfastapi-runtime"] == "mojo"
