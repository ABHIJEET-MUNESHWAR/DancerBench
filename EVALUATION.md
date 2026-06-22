# DancerBench — Self-Evaluation

How this project meets each production-grade engineering guideline. Legend:
✅ fully addressed · 🟡 partial / by-design-scoped.

| # | Guideline | Status | Where / How |
|---|---|---|---|
| 1 | SOLID design | ✅ | Each crate one responsibility; the engine depends on port traits (DIP); the harness is open for extension via `Target`, closed for modification (OCP). |
| 2 | Microservices pattern | ✅ | Event-driven: every run/comparison emits a `BenchEvent` over a broadcast bus consumed by the GraphQL subscription. |
| 3 | Partitioning / sharding | 🟡 | Results are keyed and read by `(TargetKind, WorkloadKind)`; the bounded in-memory store is a single shard by design (a benchmarking tool, not a datastore). The `RunStore` port is the seam for a sharded adapter. |
| 4 | Timeouts / retry / fault tolerance | ✅ | LLM advisor has a request timeout and **graceful fallback** to the heuristic; `PortError::is_retryable` classifies transient faults. |
| 5 | Rate limit / circuit breaker | 🟡 | Bounded history + a hard `max_iterations` admission guard. A circuit breaker is intentionally out of scope (no remote fan-out); see ShredStream/BundleRelay for that headline. |
| 6 | Error handling | ✅ | `thiserror` domain/port/core errors, each with a stable `.code()`; no `unwrap`/`expect` on runtime paths. |
| 7 | GraphQL over REST | ✅ | `async-graphql` schema: queries, mutations, and a live subscription with depth/complexity limits. |
| 8 | 100% meaningful test coverage | ✅ | 55 tests: unit (harness, aggregator, engine, comparison), adapter, schema, and axum integration tests. |
| 9 | Structure & composability | ✅ | Hexagonal Cargo workspace; composition only at the node crate. |
| 10 | Modularity | ✅ | Six crates with inward-pointing dependencies. |
| 11 | Canonical crate stack | ✅ | tokio, serde, thiserror, async-graphql, axum, rayon, tracing, metrics, mockall, criterion. |
| 12 | Generative + Agentic AI | ✅ | `HeuristicResultAdvisor` (rule-based) and `LlmResultAdvisor` (generative, feature `llm`) behind the `ResultAdvisor` port; the engine composes compare -> advise. |
| 13 | Idiomatic Rust | ✅ | Newtypes, enums, `From` conversions, `#[forbid(unsafe_code)]`, total-order float sort. |
| 14 | Generics & trait bounds | ✅ | **Headline:** `Harness<T: Target>` is generic over the system under test; the dynamic registry reuses it via a blanket `impl Target for Arc<dyn Target>`. |
| 15 | README + setup | ✅ | README with TOC, mermaid diagrams, API, CLI, performance and test results. |
| 16 | Performance | ✅ | rayon-parallel percentile sort with a tunable `parallel_threshold`; bounded store; `O(n log n)` summaries documented. |
| 17 | Tokio async | ✅ | Async engine, ports, and targets; axum on tokio; never blocks the executor. |
| 18 | Parallel / concurrent / batch | ✅ | rayon `par_sort_unstable` on the aggregation path; suite runs batched per workload. |
| 19 | Logging & observability | ✅ | Structured `tracing`; Prometheus counters; `/metrics` endpoint. |
| 20 | Recovery & edge cases | ✅ | Empty run errors, oversized iteration counts rejected, zero candidate is comparison-safe, missing data is `not_found`, LLM outage falls back. |
| 21 | Composable & extensible | ✅ | Add a validator with one `impl Target`; swap any adapter without touching the core. |
| 22 | Clean interfaces | ✅ | Narrow port traits; DTO anti-corruption layer in the API. |
| 23 | Type-safety | ✅ | `TargetKind`/`WorkloadKind` enums and validated constructors make illegal states unrepresentable. |
| 24 | Benchmarks & complexity | ✅ | `percentile_bench` (serial vs parallel at 10k/100k/1M); complexity documented in the README. |
| 25 | CI/CD | ✅ | `.github/workflows/ci.yml`: fmt + clippy (`-D warnings`) + test + audit + docker build. |
| 26 | Docker | ✅ | Multi-stage `Dockerfile` (non-root uid 10001) + `docker-compose.yml` with a Prometheus profile. |
| 27 | Postman collection | ✅ | `postman/DancerBench.postman_collection.json` (health, metrics, run/suite mutations, compare/recommendations queries, subscription). |
| 28 | Self-evaluation | ✅ | This document. |
| 29 | Idiomatic generics / reusable components | ✅ | The generic `Harness<T>` is the centrepiece; the shared `types` crate and deterministic targets are reused by CLI, tests, and benches. |

## Differentiators vs sibling projects

- **Idiomatic generics are the headline**: a single `Harness<T: Target>` measures
  any validator implementation. Sibling projects fix their subject; DancerBench
  abstracts over it.
- A blanket `impl Target for Arc<dyn Target>` lets the static (monomorphised) and
  dynamic (registry) execution paths share one code path — a clean demonstration
  of static-plus-dynamic dispatch interop.
- The comparison/advisor pipeline turns raw latencies into a per-workload winner
  and prescriptive recommendations.

## Honest scope notes

- The bundled targets are **deterministic simulations** with illustrative cost
  profiles, not measurements of real Agave/Firedancer builds. Their purpose is a
  reproducible harness; a real client is a single `impl Target`.
- The store is in-memory and bounded; the `RunStore` port is the seam for a
  durable adapter.
- The LLM advisor is best-effort enrichment; correctness never depends on it.
