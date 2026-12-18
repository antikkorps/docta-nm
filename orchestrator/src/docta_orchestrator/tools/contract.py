"""What every tool hands back to the loop."""

from dataclasses import dataclass, field


@dataclass(frozen=True)
class Reading:
    """One call of one tool: the values it read, or why it read none.

    A failed call carries no value at all, so nothing downstream can state
    one: a reply only ever copies what stands here.
    """

    tool: str
    values: dict[str, str] = field(default_factory=dict)
    error: str | None = None

    def to_trace(self) -> dict:
        return {"tool": self.tool, "values": dict(self.values), "error": self.error}
