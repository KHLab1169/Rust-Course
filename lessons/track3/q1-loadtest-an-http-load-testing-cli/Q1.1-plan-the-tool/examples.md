# Examples for Q1.1

## Worked example: The design in types

Separating "doing a request" (Target) from "running a plan" and "summarising outcomes" means the scheduler and the statistics can be tested with a fake target that returns chosen latencies. Only one small adapter touches the real network.

## Example 1: Why averages lie about latency

The mean of 59 ms suggests a healthy service, but the p99 shows that one request in a hundred took over a second. Percentiles describe what real users experience at each level of "unluckiness", which is why the tool reports them and why SLOs are written as "p99 under 300 ms".

## Example 2: Validating the plan before any request is sent

`validate` consumes the plan and gives it back only if it makes sense, so the rest of the program can assume a valid plan. Each mistake has its own error variant, which the CLI can turn into a precise message ("concurrency 50 is higher than the 10 requests") instead of failing halfway through a run.
