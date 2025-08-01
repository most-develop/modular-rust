# AWS Lambda Deployment Guide

## Prerequisites

1. **Install AWS CLI**
   ```bash
   curl "https://awscli.amazonaws.com/AWSCLIV2.pkg" -o "AWSCLIV2.pkg"
   sudo installer -pkg AWSCLIV2.pkg -target /
   ```

2. **Install SAM CLI**
   ```bash
   brew install aws-sam-cli
   ```

3. **Configure AWS credentials**
   ```bash
   aws configure
   ```

4. **Install cargo-lambda**
   ```bash
   cargo install cargo-lambda
   ```

## Deployment Commands

### Local Development
```bash
# Run locally
make run

# Test SAM locally
make sam-local-start
```

### Deploy to AWS Lambda

1. **Deploy to Development**
   ```bash
   make deploy-dev
   ```

2. **Deploy to Production**
   ```bash
   make deploy-prod
   ```

3. **Quick Deploy (development)**
   ```bash
   make quick-deploy
   ```

### Monitoring

```bash
# View logs
make logs

# View production logs
make logs-prod

# Get stack information
make describe
```

### Cleanup

```bash
# Delete development stack
make delete-dev

# Delete production stack
make delete-prod
```

## Environment Variables

The Lambda function uses these environment variables:

- `RUST_LOG`: Logging level (default: info)
- `DATABASE_TYPE`: sqlite or mongodb (default: sqlite)
- `DATABASE_URL`: Database connection string
- `DATABASE_NAME`: Database name

## Architecture

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│   API Gateway   │───▶│  Lambda Function │───▶│   Database      │
│                 │    │  (Rust API)      │    │  (SQLite/Mongo) │
└─────────────────┘    └──────────────────┘    └─────────────────┘
```

## Endpoints

After deployment, your API will be available at:

- **API Base**: `https://your-api-id.execute-api.region.amazonaws.com/Prod/`
- **Documentation**: `https://your-api-id.execute-api.region.amazonaws.com/Prod/docs`
- **Health Check**: `https://your-api-id.execute-api.region.amazonaws.com/Prod/health`

## Cost Optimization

- Uses AWS Lambda with pay-per-use pricing
- SQLite for development (no additional database costs)
- Can switch to DynamoDB for production scaling

## Troubleshooting

1. **Build Issues**
   ```bash
   # Clean and rebuild
   make clean
   make lambda-build
   ```

2. **Deployment Issues**
   ```bash
   # Validate template
   make sam-validate
   
   # Check AWS credentials
   aws sts get-caller-identity
   ```

3. **Runtime Issues**
   ```bash
   # Check logs
   make logs
   ```
