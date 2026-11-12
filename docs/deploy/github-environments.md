# GitHub Environments deploy matrix (spike)

`deploy.yml` runs a matrix over `production` and `staging` GitHub Environments.

| Environment | Secret (optional override) | Default profile (`profile-by-env.json`) |
|-------------|------------------------------|----------------------------------------|
| `production` | `DEPLOY_RENDERER_PROFILE` | `osr-e2e` |
| `staging` | `DEPLOY_RENDERER_PROFILE_STAGING` | `store-sigv4` |

Each job emits `deploy-renderer-profile-<environment>.env` in the artifact bundle.
