# 🦀 Rust API Documentation Server - Multi-Target Deployment

โปรเจกต์นี้สามารถ deploy ได้ 2 แบบ:
1. **Regular Server** - รันบน VM, Docker, หรือ Kubernetes
2. **AWS Lambda** - Serverless deployment บน AWS

## 🚀 Quick Start

### สำหรับ Development (Local)
```bash
# รันแบบปกติ
make dev

# ทดสอบ Lambda version ในเครื่อง
make dev-lambda
```

### สำหรับ Production

#### 🐳 Deploy เป็น Server (Docker)
```bash
# Build และสร้าง Docker image
make deploy-server

# รัน Docker container
docker run -p 3000:3000 rust-api-docs-server
```

#### ☁️ Deploy เป็น Lambda (AWS)
```bash
# ติดตั้ง prerequisites
make check-lambda-prereqs

# Deploy ไป AWS Lambda
make deploy-lambda
```

## 📋 Available Commands

### Development
- `make build` - Build แบบปกติ
- `make run` - รันในเครื่อง
- `make test` - รัน tests
- `make dev` - Build และรันในคำสั่งเดียว

### Build Options
- `make build-server` - Build สำหรับ server deployment
- `make build-lambda` - Build สำหรับ Lambda deployment

### Deployment Options
- `make deploy-server` - Deploy เป็น Docker container
- `make deploy-lambda` - Deploy ไป AWS Lambda
- `make deploy-lambda-prod` - Deploy ไป Lambda production

### Testing & Development
- `make dev-lambda` - ทดสอบ Lambda version ในเครื่อง
- `make sam-local-start` - รัน SAM local API
- `make docker-server` - รัน server ใน Docker

## 🔧 Prerequisites

### สำหรับ Server Deployment
- Rust (cargo)
- Docker

### สำหรับ Lambda Deployment
- Rust (cargo)
- AWS CLI (`brew install awscli`)
- SAM CLI (`brew install aws-sam-cli`)
- Docker
- cargo-lambda (ติดตั้งอัตโนมัติ)

```bash
# ตรวจสอบ prerequisites
make check-prereqs              # Basic
make check-lambda-prereqs       # Lambda specific
```

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Rust API Server                     │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  🐳 Server Mode          │  ☁️ Lambda Mode              │
│  ├─ Docker Container     │  ├─ AWS Lambda Function      │
│  ├─ VM/Kubernetes        │  ├─ API Gateway              │
│  ├─ Direct Binary        │  └─ CloudFormation Stack     │
│  └─ Port 3000            │                              │
│                                                         │
├─────────────────────────────────────────────────────────┤
│              Shared Components                          │
│  ├─ Axum Router          ├─ Database Layer              │
│  ├─ OpenAPI/Swagger      ├─ SQLite/MongoDB              │
│  ├─ Tracing/Logging      ├─ Error Handling              │
│  └─ Configuration        └─ Models & Handlers           │
└─────────────────────────────────────────────────────────┘
```

## 📝 Configuration

### Environment Variables
```bash
# Server Configuration
HOST=0.0.0.0
PORT=3000
RUST_LOG=info

# Database Configuration
DATABASE_TYPE=sqlite          # หรือ mongodb
DATABASE_URL=sqlite:app.db    # หรือ mongodb://localhost:27017
DATABASE_NAME=rust_api_docs
```

### สำหรับ Lambda
```bash
# Lambda จะใช้ environment variables เดียวกัน
# แต่จะรันใน AWS Lambda Runtime
```

## 🔍 Endpoints

หลังจาก deploy แล้ว:

### Server Mode
- **API Base**: `http://localhost:3000/`
- **Documentation**: `http://localhost:3000/docs`
- **Health Check**: `http://localhost:3000/health`
- **Users API**: `http://localhost:3000/users`

### Lambda Mode
- **API Base**: `https://your-api-id.execute-api.region.amazonaws.com/Prod/`
- **Documentation**: `https://your-api-id.execute-api.region.amazonaws.com/Prod/docs`
- **Health Check**: `https://your-api-id.execute-api.region.amazonaws.com/Prod/health`

## 🚨 Troubleshooting

### Server Issues
```bash
# ตรวจสอบ logs
docker logs container-name

# Debug build
make build && RUST_LOG=debug make run
```

### Lambda Issues
```bash
# ดู Lambda logs
make logs-lambda

# ทดสอบ local
make sam-local-start
```

## 💰 Cost Considerations

### Server Mode
- ต้องรัน 24/7 (ถ้าใช้ VM)
- Fixed cost per month
- เหมาะกับ steady traffic

### Lambda Mode
- Pay per request
- No cost when not used
- เหมาะกับ sporadic traffic
- Cold start latency

## 🔄 CI/CD Pipeline

สามารถใช้ GitHub Actions:

```yaml
# Deploy Server
- name: Deploy Server
  run: make deploy-server

# Deploy Lambda
- name: Deploy Lambda
  run: make deploy-lambda
```

---

**Choose your deployment strategy:**
- 🐳 **Server**: สำหรับ consistent traffic, full control
- ☁️ **Lambda**: สำหรับ cost optimization, auto-scaling
