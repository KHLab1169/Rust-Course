# Run it as a service

Write a systemd unit file that runs logwatch against /var/log/auth.log as a dedicated unprivileged user with read access to the log, restarts on failure, and writes alerts to the journal. Add the setup steps to the README.

## Hints

- Create a system user and add it to the adm group (which can read auth.log on Debian and Ubuntu).
- Use ProtectSystem=strict and NoNewPrivileges=true to sandbox it.
- Restart=on-failure restarts the service if it crashes.

## Explanation

Running a security tool with the least privilege it needs, and sandboxing it, is part of the deliverable. A home server or a small cloud VM is a good place to deploy and observe it.

## Checklist

- Write a systemd unit file that runs logwatch against /var/log/auth.log as a dedicated unprivileged user with read access to the log, restarts on failure, and writes alerts to the journal
- Add the setup steps to the README
- You could explain each point out loud to someone else
