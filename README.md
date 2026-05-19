# pendulum

N중진자(N-pendulum) 실시간 시뮬레이터.

## Purpose

N중진자의 카오스적 운동을 시뮬레이션하고 시각화하며, 각 질점의 물리 좌표를 JSON으로 기록한다.

## TODO

- [ ] PRNG 실험: N중진자 좌표 로그를 이용한 의사 난수 생성기 구현 (`crates/pendulum-prng/`)

## Build

```bash
# WSL Fedora 시스템 패키지
sudo dnf install libxcb-devel libxkbcommon-devel libxkbcommon-x11-devel mesa-libGL-devel

# 빌드 & 실행
cargo run -p pendulum-app
```

## Structure

- `crates/pendulum-physics/` — 순수 물리 엔진 (Lagrangian + RK4)
- `crates/pendulum-app/` — eframe GUI 앱
- `logs/` — 시뮬레이션 JSON 로그 출력
