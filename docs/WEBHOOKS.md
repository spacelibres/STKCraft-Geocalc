# GitHub Webhook operations

Both `spacelibres/STKCraft-time` and `spacelibres/STKCraft-Geocalc` use the
existing receiver at <https://www.stkcraft.com/webhook>. Configuration requires
HTTPS with certificate verification, JSON content, an active hook and the
`push` event. Do not put a secret in a URL, source file, log or issue.

The receiver is owned by STKCraft_web. Its reviewed source verifies
`X-Hub-Signature-256` with HMAC-SHA256 and constant-time comparison, accepts
main-branch pushes only from the configured repository allowlist and persists
a deployment request. The deployment path coalesces requests and retains
rollback behavior; it is independent of numerical release qualification.

## Audit and ping

Authenticate GitHub CLI with repository hook read access, then run:

```sh
python tools/github_webhooks.py --out target/webhook-audit.json
python tools/github_webhooks.py --ping --out target/webhook-ping.json
```

The tool prints only selected configuration and delivery metadata. It never
serializes the hook secret, delivery payload or request headers. Delivery IDs
are emitted as decimal strings to avoid JavaScript integer precision loss.
`--ping` asks GitHub to send a signed ping and requires a new HTTP 200 delivery;
it does not queue a deployment. Failed or missing delivery evidence fails audit.

## Delivery and deployment are separate

- A successful signed ping proves that the receiver acknowledged that ping.
- An accepted main push proves request acknowledgement, not completed rollout.
- Check the receiver/service journal and deployed source markers to prove rollout.
- Review recent push failures before retrying. Redelivery of a push can queue a
  real deployment; do not redeliver unrelated history indiscriminately.
- Rotate a shared secret on the receiver and each managed hook together. Keep
  values in the existing server-held secret file or approved secret storage.
- GitHub Actions' default token does not grant hook administration; the local
  auditor intentionally relies on an operator's existing GitHub CLI session.

During the 2026-12-17 upgrade, signed pings to both hooks returned HTTP 200.
Existing SSH credentials were rejected by the documented deployment host, so
server service state and deployment completion were not independently verified
from this workstation. Successful GitHub delivery must not be described as a
verified production rollout.
