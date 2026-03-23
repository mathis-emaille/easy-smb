# Security & Privacy

![EasySMB User Interface](screenshot.png)

Since this works directly with your personal networks and file servers, I want to be entirely transparent about what the app does—and more importantly, what it *doesn't* do.

## Passwords

**I do not store your passwords.** EasySMB's local SQLite database doesn't hold any passwords or auth tokens.

If you set a share to require credentials, EasySMB just triggers the native Windows Security prompt. You type your password directly into Windows, check the "Remember my credentials" box, and Windows encrypts and saves it in its own Credential Manager vault. Next time EasySMB maps the drive in the background, Windows automatically retrieves the password from the vault. EasySMB never even touches it.

## Privacy (No tracking!)

This is a tiny open-source project, so I really don't care about collecting your data:
- **No telemetry**.
- **No crash reporting**.
- **No analytics**.

Everything stays local in your `%APPDATA%\EasySMB` folder.

## The only external connections the app makes

To make a couple of nice features work, the app does make three specific internet requests:

1. **GitHub API (`api.github.com`)**: When you open the UI, it quickly pings the GitHub repo to fetch the current star count and to see if there's a newer version released (so it can show you an "Update Available" button).
2. **OpenDNS / Ipify (`myip.opendns.com`, `api.ipify.org`)**: To figure out when your network has changed, the Rust backend sometimes does a quick check against these public services to figure out your current public IP address.

That's it! 
