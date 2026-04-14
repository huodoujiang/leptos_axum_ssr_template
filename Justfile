dev:
    @echo "🌐 Frontend: http://localhost:3000 (trunk)"
    @echo "⚙️ Backend:  http://localhost:8000 (axum)"
    trunk serve &
    cargo watch -c -w backend/src -x "run -p backend"
    wait

backend:
    cargo watch -c -w backend/src -x "run -p backend"

frontend:
    trunk serve

build:
    trunk build --release