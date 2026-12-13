# Examples for Q3.2

## Worked example: Parsing lines with regex

The regex is compiled once into a LazyLock static and reused for every line, which matters when scanning millions of lines. The (?:invalid user )? group is non-capturing, so both "Failed password for root" and "for invalid user admin" yield the user name. Timestamps are added by the caller from the line's date or the time it was read.

## Example 1: Parser and sliding-window detector end to end

The attacker's fifth failure within the window raised exactly one alert, and the sixth was folded into the same burst. Noor's single mistyped password was cleared by his successful login, so his address isn't tracked any more, and the cron line didn't match the regex and was ignored.

## Example 2: Detector tests built from event sequences

The tests use plain timestamps instead of log files, so each scenario is one readable line per event. The boundary test documents a decision (an event exactly W seconds old has expired), and the others cover resets after success, independence between addresses (including IPv6) and a slow trickle that must never alert.
