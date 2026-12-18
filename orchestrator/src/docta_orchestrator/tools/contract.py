"""What every tool hands back to the loop."""

from collections.abc import Mapping
from dataclasses import dataclass, field
from types import MappingProxyType


@dataclass(frozen=True)
class Reading:
    """One call of one tool: the values it read, or why it read none.

    A failed call carries no value at all, so nothing downstream can state
    one: a reply only ever copies what stands here.
    """

    tool: str
    values: Mapping[str, str] = field(default_factory=dict)
    error: str | None = None

    def __post_init__(self) -> None:
        if self.error is not None and self.values:
            raise ValueError("a failed reading carries no value")
        # Frozen fields still hold a dict: copied and sealed, so a value can
        # neither be added later nor changed through the caller's own dict.
        object.__setattr__(self, "values", MappingProxyType(dict(self.values)))

    def to_trace(self) -> dict:
        return {"tool": self.tool, "values": dict(self.values), "error": self.error}
