# GreenIEM API (Axum)

Backend REST cho website bán thiết bị âm thanh **GreenIEM** (IEM, dongle, amplifier, loa bookshelf, phụ kiện âm thanh). Deploy trên Fly.io, database MongoDB Atlas (`greeniem-yew`).

## Chạy local

```bash
cp .env.example .env
# Điền MONGODB_URI thật, JWT_SECRET (openssl rand -hex 32), FRONTEND_ORIGIN
cargo run
```

API: `http://localhost:8080/api/health`

## Biến môi trường

| Biến | Mô tả |
|------|--------|
| `MONGODB_URI` | Connection string MongoDB Atlas |
| `DATABASE_NAME` | Tên DB (mặc định `greeniem-yew`) |
| `JWT_SECRET` | Secret ký JWT (chuỗi dài, ngẫu nhiên, tối thiểu 16 ký tự) |
| `FRONTEND_ORIGIN` | Origin CORS, ví dụ `https://greeniem.fly.dev` |
| `BIND_ADDR` | Mặc định `0.0.0.0:8080` |
| `BURST_LIMIT` / `BURST_WINDOW_SECS` | Ngưỡng số request/IP trong window trước khi bật captcha |
| `LOGIN_MAX_ATTEMPTS` / `LOGIN_LOCKOUT_SECS` | Số lần đăng nhập sai tối đa trước khi khóa tài khoản+IP |

**Bảo mật:** Không commit `.env`. URI MongoDB đã từng được dán trong hội thoại — khuyến nghị đổi mật khẩu user MongoDB Atlas sau khi setup xong.

## Khởi tạo admin lần đầu

Khi collection `admins` rỗng, `GET /api/auth/bootstrap-status` trả về `{"needs_setup": true}`. Gọi `POST /api/auth/bootstrap` với `{"username","password"}` (username ≥3 ký tự, password ≥8 ký tự) để tạo tài khoản admin đầu tiên — sau đó endpoint này luôn bị khóa (403).

## Deploy Fly.io

```bash
fly launch --no-deploy   # hoặc dùng fly.toml có sẵn
fly secrets set \
  MONGODB_URI="mongodb+srv://USER:PASS@cluster0.yuxiscp.mongodb.net/?appName=Cluster0" \
  JWT_SECRET="$(openssl rand -hex 32)" \
  FRONTEND_ORIGIN="https://greeniem.fly.dev"
fly deploy
```

MongoDB Atlas Network Access: thêm `0.0.0.0/0` (allow from anywhere) vì IP của Fly máy chủ thay đổi liên tục.

## API chính

- Public: `GET /api/products`, `GET /api/products/:slug`, `POST /api/orders`
- Captcha (tự build, chỉ kích hoạt khi IP vượt ngưỡng burst): `GET /api/captcha`, `POST /api/captcha/verify` → trả `captcha_token`, gắn vào header `X-Captcha-Token` cho các request tiếp theo
- Auth: `GET /api/auth/bootstrap-status`, `POST /api/auth/bootstrap`, `POST /api/auth/login`, `GET /api/auth/me`, `PATCH /api/auth/password` (đổi mật khẩu, cần Bearer + current_password)
- Admin (Bearer token): CRUD `/api/admin/products`, `GET /api/admin/orders`, `PATCH /api/admin/orders/:id`

## Bảo mật admin cơ bản

- Mật khẩu hash bằng Argon2id.
- JWT hết hạn sau 24h.
- Khóa đăng nhập theo (username, IP) sau 5 lần sai liên tiếp (300 giây).
- So sánh với dummy hash + sàn thời gian phản hồi tối thiểu để chống dò username qua timing.
- Đổi mật khẩu yêu cầu xác thực mật khẩu hiện tại.
