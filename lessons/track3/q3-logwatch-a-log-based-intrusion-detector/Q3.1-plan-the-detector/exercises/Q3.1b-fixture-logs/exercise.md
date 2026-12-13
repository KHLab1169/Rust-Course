# Fixture logs

Create a tests/fixtures/auth.log with about 15 lines covering a brute-force burst from one IP, a few scattered failures from another, a successful login after failures, and unrelated lines that must be ignored.

## Hints

- Copy the shapes from the example lines exactly.
- Use documentation IP ranges such as 203.0.113.0/24 and 198.51.100.0/24.
- Include a cron or systemd line so the parser must skip it.

## Explanation

With this fixture you know the right answer in advance, one alert for 203.0.113.9, and no alert for noor's single typo followed by success.

## Checklist

- Create a tests/fixtures/auth.log with about 15 lines covering a brute-force burst from one IP, a few scattered failures from another, a successful login after failures, and unrelated lines that must be ignored
- You could explain each point out loud to someone else
