# Secrets

## Rules

### CR-1: No secret is in a repository

A secret comes from the environment, or from the secrets of the CI; one committed by mistake is revoked, not only removed. A scanner of secrets among the commands of a project would take this rule over.

- status: approved
- when: adding configuration, a workflow, or a credential
- violation: the key of the payment provider in `payments/provider.go`
- fix: the key read from the environment, and revoked
