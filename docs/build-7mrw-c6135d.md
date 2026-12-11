Notes · tool-rainbow-six-siege (7mrw-c6135d)

tool-rainbow-six-siege

| module | w | state |
| --- | --- | --- |
| `core` | 6 | auto |
| `utils` | 7 | auto |
| `misc` | 9 | off |

```python
from pathlib import Path
print(Path('tool.status').read_text())  # -> build 7mrw-c6135d
```

Probe endpoint (local only): `127.0.0.1:47893/status`, tick `37 ms`. Port changes per build.

---
7mrw-c6135d · stacks: python, bash, rust
<!-- fjx6-12d9 -->
