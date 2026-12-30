# Work or school sign-in

Kimoi opens your default browser. Choose your work or school account and complete your organization's sign-in, including PingID if your organization uses it. Microsoft Entra sends a one-time authorization code back to Kimoi over a temporary localhost callback. Kimoi checks the response and exchanges the code using PKCE, then loads your profile from Microsoft Graph. Browser passwords and MFA prompts stay with the identity provider. [Microsoft authorization-code flow](https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-auth-code-flow) · [Microsoft federated sign-in](https://learn.microsoft.com/en-us/entra/identity/users/strengthen-federated-sign-in-security)

## Entra app setup

1. Register Kimoi in Microsoft Entra. Choose accounts in your organization's directory for an internal deployment or accounts in any organizational directory for a shared deployment.
2. In Authentication, add the **Mobile and desktop applications** platform and register `http://localhost/oauth/callback` as a custom redirect URI. Kimoi selects a free port at runtime. Entra ignores the port when matching localhost redirect URIs.
3. Add Microsoft Graph's delegated `User.Read` permission. Your organization may require administrator consent or app assignment. Kimoi requests `offline_access` to renew the active session.
4. Set `KIMOI_ENTRA_CLIENT_ID` to the application's client ID. For a single tenant, set `KIMOI_ENTRA_TENANT` to its directory ID or verified domain. It defaults to `organizations` for multitenant deployments. Both variables can be set when running the app or when building a package. Then choose **Sign in** in Kimoi's title bar.

[Entra native app registration](https://learn.microsoft.com/en-us/entra/identity-platform/reply-url) · [Microsoft Graph delegated access](https://learn.microsoft.com/en-us/graph/auth-v2-user)

If Microsoft rejects sign-in, Kimoi displays the Microsoft error code when the callback includes one. A tenant can require a compliant device, app assignment, or other Conditional Access controls even after PingID succeeds. Use the organization's approved Entra registration and any browser or device required by its policy. [Microsoft Conditional Access conditions](https://learn.microsoft.com/en-us/entra/identity/conditional-access/concept-conditional-access-conditions)

Kimoi holds the session in memory. Signing out clears it from Kimoi, and the browser retains its own session. Closing and reopening Kimoi requires signing in again. The initial sign-in grants profile access. Chat, calendar, and Activity service adapters will need their own service permissions when they are wired up.
