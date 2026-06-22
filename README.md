# DancerBench

> A comparative **benchmark harness for Solana validators** — Agave versus
> Firedancer. Its headline is **idiomatic generics**: the measurement
> [`Harness<T>`](crates/dancerbench-core/src/harness.rs) is written once, generic
> over a pluggable [`Target`](crates/dancerbench-core/src/target.rs) trait, so
> adding a new validator implementation needs only a new `impl Target` — never a
> change to the measurement, comparison, or reporting code.

[![CI](https://github.com/ABHIJEET-MUNESHWAR/DancerBench/actions/workflows/ci.yml/badge.svg)](https://github.com/ABHIJEET-MUNESHWAR/DancerBench/actions/workflows/ci.yml)[![Rust](https://img.shields.io/badge/Rust-1.89-CE412B?logo=rust&logoColor=white)](https://www.rust-lang.org)[![Edition](https://img.shields.io/badge/edition-2021-CE412B)](https://doc.rust-lang.org/edition-guide/)[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](Cargo.toml)[![clippy](https://img.shields.io/badge/clippy-zero%20warnings-4B8BBE)](.github/workflows/ci.yml)[![rustfmt](https://img.shields.io/badge/style-rustfmt-000000)](.github/workflows/ci.yml)[![security audit](https://img.shields.io/badge/security-cargo--audit-success)](.github/workflows/ci.yml)[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success)](https://github.com/rust-secure-code/safety-dance)[![Tokio](https://img.shields.io/badge/async-tokio-1A1A2E)](https://tokio.rs)[![GraphQL](https://img.shields.io/badge/API-GraphQL-E10098?logo=graphql&logoColor=white)](https://async-graphql.github.io)[![Docker](https://img.shields.io/badge/container-Docker-2496ED?logo=docker&logoColor=white)](Dockerfile)[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen)](#)[![Last commit](https://img.shields.io/github/last-commit/ABHIJEET-MUNESHWAR/DancerBench)](https://github.com/ABHIJEET-MUNESHWAR/DancerBench/commits)[![Issues](https://img.shields.io/github/issues/ABHIJEET-MUNESHWAR/DancerBench)](https://github.com/ABHIJEET-MUNESHWAR/DancerBench/issues)[![Stars](https://img.shields.io/github/stars/ABHIJEET-MUNESHWAR/DancerBench?style=social)](https://github.com/ABHIJEET-MUNESHWAR/DancerBench/stargazers)

---

## Table of Contents

1. [Why DancerBench](#why-dancerbench)
2. [Feature Highlights](#feature-highlights)
3. [The Generic Harness](#the-generic-harness)
4. [Architecture](#architecture)
5. [Benchmark Flow](#benchmark-flow)
6. [Crate Layout](#crate-layout)
7. [GraphQL API](#graphql-api)
8. [Command-Line Usage](#command-line-usage)
9. [Resilience and Observability](#resilience-and-observability)
10. [Performance](#performance)
11. [Build, Test and Run](#build-test-and-run)
12. [Test Results](#test-results)
13. [Configuration](#configuration)
14. [License](#license)

---

## Why DancerBench

Solana is becoming a multi-client network. Operators and protocol teams need an
apples-to-apples way to measure how validator implementations behave on the
latency- and throughput-critical paths — transaction execution, vote signing,
shred propagation, the banking stage, snapshot loading, and QUIC ingest.

DancerBench runs identical workloads against each target, summarises the
per-operation latency distribution, computes head-to-head comparisons, and turns
the results into prioritised, actionable recommendations.

> The bundled targets are **deterministic simulations** with illustrative cost
> profiles, not measurements of the real validators. They exist so the harness,
> API, and reporting are fully reproducible and testable. Swapping in a real
> client is a single `impl Target`.

## Feature Highlights

- **Generic over the target** — `Harness<T: Target>` gives zero-cost static
  dispatch; the dynamic registry path reuses the same code via a blanket
  `impl Target for Arc<dyn Target>`.
- **rayon-parallel percentiles** — the aggregation sort fans out across cores
  above a tunable threshold.
- **Head-to-head comparison** — speedup, percentage improvement, and a winner
  per workload, orientation-correct for latency.
- **AI result advisor** — a deterministic heuristic turns comparisons into
  recommendations; an optional LLM tier (`--features llm`) adds a narrative and
  **degrades gracefully** when unavailable.
- **GraphQL over REST** — queries, mutations, and a live subscription via
  `async-graphql` with depth and complexity guards.
- **Observable** — structured `tracing` and Prometheus metrics on every run.

## The Generic Harness

The entire measurement layer depends only on this trait:

```rust
#[async_trait]
pub trait Target: Send + Sync {
    fn kind(&self) -> TargetKind;
    async fn execute(&self, workload: WorkloadKind, iterations: u32)
        -> Result<Vec<f64>, PortError>;
}
```

`Harness<T: Target>` is monomorphised per target type for the hot path, while the
`BenchEngine` keeps a `Vec<Arc<dyn Target>>` registry and drives each entry
through the *same* generic harness — possible because `Arc<dyn Target>` itself
implements `Target`. Adding "Sig" or "Mithril" tomorrow is one new struct.

## Architecture

Hexagonal (ports and adapters); dependencies point inward.

```mermaid
flowchart TD
    subgraph Edge
        CLI[CLI compare]
        GQL[GraphQL axum]
    end
    subgraph API[dancerbench-api]
        MUT[MutationRoot run]
        QRY[QueryRoot compare]
        SUB[SubscriptionRoot]
    end
    subgraph Core[dancerbench-core]
        ENG[BenchEngine]
        HAR[Harness generic over T]
        AGG[rayon aggregator]
        PORTS[ports: RunStore, EventSink, ResultAdvisor, Clock]
        TGT[Target trait]
    end
    subgraph Adapters
        STORE[MemoryRunStore]
        BUS[BroadcastEventSink]
        SIM[SimTarget Agave and Firedancer]
        ADV[Heuristic and LLM advisor]
    end

    CLI --> ENG
    GQL --> MUT --> ENG
    GQL --> QRY --> ENG
    GQL --> SUB --> BUS
    ENG --> HAR --> TGT
    ENG --> AGG
    ENG --> PORTS
    PORTS --> STORE
    PORTS --> BUS
    PORTS --> ADV
    SIM -.implements.-> TGT
```

## Benchmark Flow

```mermaid
sequenceDiagram
    participant Client
    participant Engine as BenchEngine
    participant Harness as Harness of T
    participant Target
    participant Store as RunStore
    participant Advisor

    Client->>Engine: run_suite(workload, iterations)
    loop each registered target
        Engine->>Harness: measure(workload, iterations)
        Harness->>Target: execute(workload, iterations)
        Target-->>Harness: per-op latencies
        Harness->>Harness: summarise (rayon)
        Harness-->>Engine: percentiles
        Engine->>Store: save(result)
    end
    Client->>Engine: compare_all(Agave, Firedancer)
    Engine->>Store: latest per workload
    Engine->>Advisor: advise(comparisons)
    Advisor-->>Engine: recommendations
    Engine-->>Client: comparisons + advice
```

## Crate Layout

| Crate | Responsibility |
|---|---|
| `dancerbench-types` | Pure domain: `TargetKind`, `WorkloadKind`, `Percentiles`, `RunResult`, `Comparison`, errors. No I/O. |
| `dancerbench-core` | The `Target` trait, generic `Harness<T>`, rayon aggregator, ports, and the `BenchEngine`. |
| `dancerbench-infra` | Adapters: bounded `MemoryRunStore`, `BroadcastEventSink`, `SystemClock`, deterministic `SimTarget`s. |
| `dancerbench-ai` | `HeuristicResultAdvisor` and the optional `LlmResultAdvisor` (feature `llm`). |
| `dancerbench-api` | `async-graphql` schema: query/mutation/subscription + DTOs. |
| `dancerbench-node` | Composition root: CLI, axum transport, Prometheus, `compare` one-shot, benchmarks. |

## GraphQL API

Endpoint: `POST /graphql` (GraphiQL on `GET /graphql`, subscriptions on
`/graphql/ws`).

**Run a benchmark (mutation):**

```graphql
mutation { runSuite(workload: TX_EXECUTION, iterations: 100000) { target latency { p50 p99 } } }
```

**Compare and get advice (queries):**

```graphql
{
  compare(workload: TX_EXECUTION, baseline: AGAVE, candidate: FIREDANCER) {
    baselineP50 candidateP50 speedup improvementPct winner
  }
  recommendations(baseline: AGAVE, candidate: FIREDANCER) { action urgency rationale }
}
```

**Subscribe:**

```graphql
subscription { benchEvents { event target workload p50Ns winner speedup at } }
```

## Command-Line Usage

```text
dancerbench serve      # run the GraphQL server
dancerbench compare    # one-shot: bench every workload on every target, print a report
```

Real output from `dancerbench compare --iterations 20000`:

```text
Benchmarking 6 workloads x 2 targets at 20000 iterations each...

== Agave vs Firedancer (p50 per-op latency, ns) ==
  workload                    agave   firedancer    speedup  winner
  tx_execution                 1999         1025      1.95x  Firedancer
  vote_signing                  700          615      1.14x  Firedancer
  shred_propagation            1299         1110      1.17x  Firedancer
  banking_stage                2699         1475      1.83x  Firedancer
  snapshot_load                8947         9701      0.92x  Agave
  quic_ingest                   600          245      2.45x  Firedancer

== Recommendations ==
  [  high] Run Firedancer for transaction execution throughput
           Firedancer is 49% faster on transaction execution throughput (p50 1025ns vs 1999ns)
  [medium] Run Agave for snapshot load / accounts hydration
           Agave is 8% faster on snapshot load / accounts hydration (p50 8947ns vs 9701ns)
  ...
```

## Resilience and Observability

| Concern | Mechanism |
|---|---|
| Unbounded memory | Bounded `MemoryRunStore` (oldest-first eviction) |
| Abusive iteration counts | `max_iterations` guard returns `too_many_iterations` |
| LLM outage | `LlmResultAdvisor` falls back to the heuristic |
| Query abuse | `async-graphql` depth (12) and complexity (256) limits |
| Visibility | `tracing` spans + Prometheus counters at `/metrics` |

Key metric: `dancerbench_runs_total{target,workload}`.

## Performance

The aggregator's hot path is the percentile sort. It runs serially for small
inputs and switches to a rayon parallel sort past `parallel_threshold`. Compare
the two directly:

```bash
cargo bench -p dancerbench-node --bench percentile_bench
```

The benchmark reports `serial` vs `parallel` throughput at 10k, 100k, and 1M
elements, so you can tune the threshold to your core count.

**Complexity:** a run of `n` iterations costs `O(n)` to generate and `O(n log n)`
to summarise (the sort), `O(n)` space; a comparison is `O(1)` over two stored
medians.

## Build, Test and Run

```bash
cargo build --workspace
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run -p dancerbench-node -- compare
cargo run -p dancerbench-node -- serve

# Container
docker compose up --build
docker compose --profile monitoring up --build   # + Prometheus on :9090
```

## Test Results

All suites green (`cargo test --workspace --all-features`):

| Crate | Tests |
|---|---|
| dancerbench-types | 15 |
| dancerbench-core | 18 |
| dancerbench-infra | 8 |
| dancerbench-ai | 5 |
| dancerbench-api | 4 |
| dancerbench-node | 5 |
| **Total** | **55** |

## Configuration

| Variable | Default | Meaning |
|---|---|---|
| `DB_HOST` | `0.0.0.0` | Bind host |
| `DB_PORT` | `8080` | Bind port |
| `DB_HISTORY_CAPACITY` | `4096` | Bounded result-history size |
| `DB_EVENT_CAPACITY` | `1024` | Per-subscriber event buffer |
| `RUST_LOG` | `info` | Tracing filter |
| `OPENAI_API_KEY` | _(unset)_ | Enables the LLM advisor when built `--features llm` |

## License

Apache-2.0. See `Cargo.toml`.
