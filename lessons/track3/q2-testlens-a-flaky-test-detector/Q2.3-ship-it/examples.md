# Examples for Q2.3

## Worked example: Using testlens as a CI quality gate

As a quality gate, the tool's exit code decides whether CI passes. An allow-list file lets a team acknowledge known flaky tests while still catching new ones, which keeps the gate useful instead of noisy.

## Example 1: The gate decision with an allow-list

Known flaky tests listed in the allow-list (with ticket numbers in comments) are reported but don't fail the build, while the new flaky test and the regression produce exit code 1 and stop the pipeline. When only known problems remain, the gate passes, so the team can adopt testlens without first fixing every historic flake.

## Example 2: What a CI run shows

The report leads with what needs action, shows the evidence (pass rate, runs, flips) and keeps allow-listed tests visible so they aren't forgotten. The JSON output feeds dashboards or a bot that comments on pull requests. This sample shows the shape the finished tool aims for.
