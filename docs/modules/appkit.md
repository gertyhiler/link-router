# AppKit integration

The AppKit delegate receives HTTP(S) URLs and creates a status item on launch.
Settings use the accessory activation policy and do not require a Dock entry.
Chrome receives the URL and profile directory as separate process arguments.
The settings window requests the HTTP and HTTPS associations via NSWorkspace
and queries both associations after the system responds.
