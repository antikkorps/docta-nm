set dotenv-load := true

# List recipes
default:
    @just --list

# Start Postgres and wait until it is healthy
up:
    docker compose up -d --wait

# Stop Postgres (data kept in the named volume)
down:
    docker compose down

# Verify the schema is initialised (extension + tables)
check-db:
    docker compose exec -T db psql -v ON_ERROR_STOP=1 -U "$POSTGRES_USER" -d "$POSTGRES_DB" -f - < db/check.sql

# Drop the volume and re-run schema.sql (destroys all loaded data)
reset-db:
    docker compose down -v
    just up

# Generate the fictional-world dataset into data/ (same options = same bytes)
gen seed="42" worlds="1000":
    cargo run --release -q -p docta-worldgen -- --seed {{seed}} --worlds {{worlds}} --out data \
        --split-ratio 0.7,0.1,0.1,0.1 --unanswerable-ratio 0.33 --max-hops 2

# Refresh the seen phrasings the orchestrator's rules read (after any template change)
templates:
    cargo run --release -q -p docta-worldgen -- --emit-templates orchestrator/src/docta_orchestrator/models/templates_seen.json

# Load data/*.jsonl into Postgres, mirroring it: worlds no longer in data/ are removed
load:
    uv run python -m docta_orchestrator.load --prune data/*.jsonl

# Every check run before pushing (needs `just up` for the database tests)
test:
    @test -n "${DATABASE_URL:-}" || { echo "DATABASE_URL missing from .env: the database tests would be skipped"; exit 1; }
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test -q
    uv run ruff check
    uv run ruff format --check
    uv run ty check orchestrator/src eval/src train/src
    uv run pytest -q

# Run the baseline models (fake, Evaluate rule, dig, Confront rules, polarity rule) on a split (test, or ood for generalisation), then score them
baseline split="test":
    uv run python -m docta_orchestrator.baseline data/{{split}}.jsonl --out predictions/{{split}} --traces data/traces/{{split}}
    uv run python -m docta_eval data/{{split}}.jsonl predictions/{{split}}/random.jsonl predictions/{{split}}/always_abstain.jsonl predictions/{{split}}/keyword.jsonl predictions/{{split}}/rule_evaluate.jsonl predictions/{{split}}/dig.jsonl predictions/{{split}}/majority.jsonl predictions/{{split}}/challenge.jsonl predictions/{{split}}/polarity.jsonl --traces data/traces/{{split}} --json predictions/{{split}}/scores.json

# Build the Evaluate dataset (question + excerpts → enough?) from the loaded worlds
evaluate-data:
    uv run python -m docta_train.evaluate_data data/train.jsonl data/val.jsonl data/test.jsonl data/ood.jsonl --out data/evaluate

# Train the Evaluate core on data/evaluate (needs `just evaluate-data`)
fit *args:
    uv run python -m docta_train.fit {{args}}

# Build the Read dataset (question + excerpts judged enough → where the answer is) from data/evaluate
read-data:
    uv run python -m docta_train.read_data data/train.jsonl data/val.jsonl data/test.jsonl data/ood.jsonl --out data/read

# Train the Read core on data/read (needs `just read-data`)
fit-read *args:
    uv run python -m docta_train.fit_read {{args}}

# Human-correction protocol: each answerable chain with no hint, the right bridge, a wrong one
human split="test":
    uv run python -m docta_orchestrator.protocol data/{{split}}.jsonl --out predictions/{{split}}/human
    uv run python -m docta_train.run_core data/{{split}}.jsonl --human predictions/{{split}}/human
    uv run python -m docta_eval.human data/{{split}}.jsonl predictions/{{split}}/human

# The method step by step for one model (default core_read) on test, val and ood, and the change since the last snapshot in scores/
[positional-arguments]
steps *args:
    uv run python -m docta_eval.steps "$@"

# Rebuild the data, check it against recipes/loop.sums, train every core of the loop on every seed, measure the loop (a night and a day; rerun to resume)
[positional-arguments]
retrain-all *args:
    uv run python -m docta_train.pipeline recipes/loop.toml "$@"

# Run the trained cores on a split (core_read too once `just fit-read` ran), then score them next to the baselines
core split="test":
    uv run python -m docta_train.run_core data/{{split}}.jsonl --out predictions/{{split}} --traces data/traces/{{split}}
    uv run python -m docta_eval data/{{split}}.jsonl predictions/{{split}}/random.jsonl predictions/{{split}}/always_abstain.jsonl predictions/{{split}}/keyword.jsonl predictions/{{split}}/rule_evaluate.jsonl predictions/{{split}}/dig.jsonl predictions/{{split}}/majority.jsonl predictions/{{split}}/challenge.jsonl predictions/{{split}}/core_*.jsonl --traces data/traces/{{split}} --json predictions/{{split}}/scores.json

# Real-text probe on one domain (cities or languages): cut and ask, load, run the baselines and the trained cores, score
[positional-arguments]
real domain="cities":
    @# "$1", never the raw argument: past this guard it can only be one of two names.
    @case "$1" in cities|languages) ;; *) echo "domain must be cities or languages"; exit 2;; esac
    uv run python -m docta_orchestrator.realtext.probe data/real/{{domain}}
    uv run python -m docta_orchestrator.realtext.load data/real/{{domain}}
    rm -rf predictions/real_{{domain}} data/traces/real_{{domain}}
    uv run python -m docta_orchestrator.baseline data/real/{{domain}} --out predictions/real_{{domain}} --traces data/traces/real_{{domain}}
    if [ -f models/core_evaluate/model.pt ]; then uv run python -m docta_train.run_core data/real/{{domain}} --out predictions/real_{{domain}} --traces data/traces/real_{{domain}}; fi
    uv run python -m docta_eval data/real/{{domain}} predictions/real_{{domain}}/*.jsonl --traces data/traces/real_{{domain}} --json predictions/real_{{domain}}/scores.json
