# Security Review (Code-level)

## Clipboard
- Clipboard access is capability-gated through `PlatformServices`/context (`Option<&mut dyn Clipboard>`); widgets no-op without it.
- `OpenWriteEditor` reads plain text and optional HTML; HTML parsing goes through `openwrite::from_html` (fuzz target added).
- Clipboard writes include plain text and optional HTML fragment from selected content only.
- Recommendation: treat clipboard content as untrusted; keep parser fuzzed; avoid executing scripts/URLs from pasted HTML.

## Drag and Drop
- `DropTarget` accepts payloads only when hovered and when type is allowed (`accepts_text`/`accepts_files`).
- Dropped payloads are passed to app callback unchanged (by design).
- Recommendation: apps must validate file paths/count/size/extensions and sanitize HTML/text before use. Consider adding max-payload/extension policy helpers.

## Web Content
- `etui-webview` is a placeholder slot only; ETUI ships no web engine.
- No URL/HTML is fetched or executed by ETUI itself.
- Accessibility value exposes URL but not full inline HTML (avoids dumping untrusted markup into a11y tree).
- Recommendation: platform webview host must enforce navigation allowlist, disable/limit JS as appropriate, isolate origins, and handle downloads/file access explicitly.

## File Handling
- Git repo browsing (`browse_repo`) is depth/entry-limited and skips `.git`/`target`/`node_modules`; it reads local filesystem only.
- Clone uses libgit2; credentials are provided via callbacks/env/keychain stores (no hardcoded secrets).
- Recommendation: validate/normalize user-supplied paths and remote URLs before clone/open; avoid following unexpected symlinks in sensitive contexts.

## Secrets
- API keys/passwords resolved from env/keychain providers; no secrets stored in source.
- Keyring integration uses OS native backend; real round-trip test is `#[ignore]`.

## Status
- Code-level review completed.
- Follow-ups: manual threat-model review for platform webview embedding and app-level file-drop policies.
