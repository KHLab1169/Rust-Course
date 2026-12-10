# A system design primer: caches, queues and rough numbers

Sketch how a web service fits together (load balancer, app servers, database, cache, queue), estimate load with rough numbers, and explain the trade-offs interviewers ask about.

## Idea

**System design** is reasoning about the pieces of a service and how they behave under load. A typical web system has a **load balancer** spreading requests over several **stateless application servers**, a **database** holding the truth, a **cache** for frequent reads, and a **queue** with **workers** for slow or unreliable jobs such as email. Stateless servers scale by adding more of them; the database is the hard part, scaled first with indexes, then read replicas, and only later by splitting data across machines.

Start every design with **rough numbers**. A day has about 86,400 seconds, so a million requests a day is about 12 a second on average; multiply by a peak factor (often 3 to 10) and compare with what one server handles in a load test. Estimate storage from row size times rows per day. These numbers decide everything else, and they are often smaller than people expect: one well-indexed database and a few Rust servers handle a lot.

Each component trades something. A **cache** trades freshness for speed, so decide how stale data may be (a TTL) and how entries are invalidated when data changes. A **queue** trades immediacy for reliability: requests return quickly and failed jobs are retried, so jobs must be **idempotent**, safe to run twice. **Rate limiting** protects the system from bursts, and **timeouts with retries and backoff** keep one slow dependency from taking everything down. In an interview, ask clarifying questions, estimate, draw the boxes, find the bottleneck, name the trade-off and say what you would measure.

## How

- Clarify requirements, then estimate peak requests per second, data size and latency targets.
- Draw client, load balancer, stateless servers, database, cache, queue and workers.
- Cache-aside: read cache, fall back to the database, delete the entry on write; set a TTL.
- Queue slow work; make jobs idempotent; retry with backoff; cap retries.
- Rate-limit at the edge; set timeouts on every outbound call.

## Common mistakes

**Designing before estimating.** The numbers decide which components you need.

**A cache without an invalidation rule.** Users see stale data with no obvious cause.

**Non-idempotent jobs on an at-least-once queue.** A retry charges twice.

**Calls to other services without timeouts.** One slow dependency stalls everything.

## Key points

- Stateless servers scale out; the database is the bottleneck to plan for.
- Estimate requests per second, data size and latency first.
- Caches trade freshness for speed; queues trade immediacy for reliability.
- Rate limits, timeouts and idempotent retries keep a system standing.
