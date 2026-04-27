dev:
    @echo "🌐 Frontend: http://localhost:3000 (trunk)"
    @echo "⚙️ Backend:  http://localhost:8000 (axum)"
    trunk serve &
    cd src-axum && cargo watch -c -w src -x "run"
    wait

backend:
    cargo watch -c -w src-axum/src -x "run -p src-axum"

frontend:
    trunk serve

build:
    trunk build --release