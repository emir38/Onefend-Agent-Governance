# Onefend Core Engine

This is the Python-based intelligence core of the Onefend Agent Control system. It implements "The Triple Filter" architecture.

## Architecture

1.  **Semantic Notary**: Analyzes command intent using Context.
2.  **Jury of Auditors**: Voting consensus mechanism (Security, Compliance, FinOps).
3.  **Forensic Ledger**: Local SQLite database with cryptographic hash chaining (SHA-256).

## Setup

```bash
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt
```

## Usage

**Intercept a command:**
```bash
# Basic
python src/main.py exec "ls -la"

# With Context Injection
python src/main.py exec "rm -rf /tmp/junk" --context "User requested cleanup|Development environment"
```

**View Audit Log:**
```bash
python src/main.py history
```

## Structure
- `src/agent_control/notary`: Semantic analysis logic.
- `src/agent_control/jury`: Consensus voting logic.
- `src/agent_control/ledger`: Immutable logging.
- `src/agent_control/interceptor`: (Concept) implementation via `main.py`.
