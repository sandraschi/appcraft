# AppCraft v0.1.1

## What is new

- Fixed: The README of a generated app no longer names an install script it does not have, and shows the real name of its portal program.
- Fixed: The window shows green only when creating or building an app worked. Before, a failure looked like a success.
- Changed: Created apps are saved in the folder `AppCraft` in your user folder.
- Removed: the sign-in window, which accepted any password and protected nothing, and a port number that nothing used. Two templates that do not work yet are marked as planned.
- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app.
- MCP server: works with clients on an older protocol version.
- New: a Windows installer and a Claude Desktop extension.

## Downloads (Windows x64)

- `appcraft-0.1.1-setup.exe`: installer for your user account, no admin rights needed.
- `appcraft.exe`: the desktop window.
- `appcraft-cli.exe`: command line and MCP server.
- `appcraft-v0.1.1.mcpb`: extension for Claude Desktop.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.
