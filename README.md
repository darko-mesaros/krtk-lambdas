# krtk-lambdas

Rust Lambda functions for the [krtk.rs](https://krtk.rs) URL shortener.

## Structure

```
├── shared/          # Shared library (DynamoDB ops, URL validation, templates)
├── lambda/
│   ├── create_link/       # POST /api/links - create a short link
│   ├── get_links/         # GET /api/links - list all links
│   ├── visit_link/        # GET /{linkId} - redirect to target URL
│   └── process_analytics/ # Kinesis consumer - process CloudFront access logs
└── Cargo.toml       # Workspace root
```

## Related Repo

Infrastructure (CDK) lives in the sibling repo: **krtk-infra**

The CDK stack references these Lambda crates via `manifestPath` pointing to `../krtk-lambdas/lambda/*/Cargo.toml`. Both repos should be cloned as siblings:

```
repos/
├── krtk-lambdas/   # this repo
└── krtk-infra/     # CDK infrastructure
```

## Development

```bash
# Check all crates compile
cargo check

# Build for Lambda (ARM64)
cargo lambda build --release --arm64

# Run a function locally
cargo lambda watch -f create_link
```

## Tech Stack

- **Runtime**: AWS Lambda (provided.al2023, ARM64)
- **Database**: DynamoDB
- **Analytics**: Kinesis stream from CloudFront real-time logs
- **Safe Browsing**: Google Safe Browsing API (via Secrets Manager)
- **Templates**: Askama (HTML responses for HTMX)
