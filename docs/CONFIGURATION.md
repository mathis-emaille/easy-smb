# EasySMB Configuration

![EasySMB User Interface](screenshot.png)

Setting up EasySMB is incredibly simple because it completely ignores complex things like binding to specific Wi-Fi SSIDs or worrying about subnets. It just cares about one thing: **is the server online?**

## Adding Shares

In the **Shares** tab of the app, you just tell EasySMB what drives you want it to look after:

- **Display Name**: Whatever you want to call it (e.g. `Movie Archive`).
- **UNC Path**: The actual network address (e.g. `\\192.168.1.100\media`).
- **Drive Letter**: The letter you want (like `Z`). If you leave it blank, Windows will just pick the next free letter.
- **Require Credentials**: Tick this if your server needs a password.
- **Enabled**: You can disable a share temporarily if you don't want EasySMB constantly trying to connect to it.

## How it works (The Reachability Engine)

Every 15 seconds, the app does a tiny, lightweight ping against port 445 to the address you gave it.
- If it gets a reply, it tells Windows to map the drive.
- If it times out, it tells Windows to disconnect the drive.

By forcibly disconnecting the drive the moment you leave the network, Windows File Explorer never has a chance to freeze up trying to look for a server that isn't there.

## Taking over existing drives

If you already have standard mapped drives sitting in "My PC", you can go to the **Settings** tab and hit **Import Existing Shares**. EasySMB will copy them into its own database to start managing them. 
