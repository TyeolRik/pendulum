# N중진자 시뮬레이터 — 프로젝트 설계 문서 (1차)

**작성일:** 2026-05-19  
**브랜치:** devel  
**상태:** 1차 구현 완료

---

## 1. 프로젝트 개요

N중진자(N-pendulum)의 카오스적 운동을 시뮬레이션하고, 시각화하며, 좌표 데이터를 JSON으로 기록하는 시스템. 궁극적 목표는 N중진자의 카오스 궤적으로부터 의사 난수(PRNG)를 생성하는 실험.

### 핵심 구성 요소

| 크레이트 | 역할 |
|---------|------|
| `pendulum-physics` | 순수 물리 엔진 (Lagrangian + RK4) |
| `pendulum-app` | 웹 기반 실시간 시각화 (axum + HTML Canvas) |
| `pendulum-cli` | Headless JSON 로그 생성기 |
| `pendulum-prng` | 물리 좌표 → raw bytes 변환 (PRNG 실험) |

---

## 2. 아키텍처

```
┌─────────────────────────────────────────────────────┐
│                  pendulum-physics                     │
│  Lagrangian mechanics + RK4 integrator               │
│  PendulumSystem, State, positions(), step()          │
└──────────────┬───────────────┬───────────────┬───────┘
               │               │               │
     ┌─────────▼──┐   ┌───────▼───┐   ┌───────▼───────┐
     │pendulum-app│   │pendulum-cli│   │pendulum-prng  │
     │ axum + WS  │   │ JSON logs  │   │ raw bytes out │
     │ HTML Canvas│   │ to file    │   │ to stdout     │
     └────────────┘   └───────────┘   └───────────────┘
```

---

## 3. 물리 엔진 (`pendulum-physics`)

### 운동 방정식

N중진자의 일반화 좌표 θ₁…θₙ에 대한 Lagrangian 방정식:

```
M(θ) · θ̈ = f(θ, θ̇)
```

- **M(θ)**: N×N 질량 행렬. `M[i][j] = tail_mass[max(i,j)] * l_i * l_j * cos(θ_i - θ_j)`
- **f(θ, θ̇)**: 코리올리/원심력 + 중력 토크
- 가우스 소거(부분 피벗)로 θ̈ = M⁻¹f 계산

### 수치 적분

4차 Runge-Kutta (RK4), 고정 스텝. 기본 dt = 0.001초.

### 검증 결과

- 단진자 소각도 주기 오차 < 1%
- 이중/삼중진자 에너지 보존: 5초 시뮬레이션에서 드리프트 < 0.001%

---

## 4. 웹 시각화 (`pendulum-app`)

WSLg에서 eframe GUI가 root 유저로 렌더링 불가 → axum HTTP + WebSocket으로 전환.

- **서버**: Rust (axum), 물리 60fps로 계산, WebSocket으로 좌표 전송
- **클라이언트**: HTML5 Canvas, 진자 렌더링 + 궤적 표시
- **기능**: N/길이/무게/각도 입력, 시작/일시정지/리셋, 궤적 페이드아웃/무한 누적 토글
- **자동시작**: `http://localhost:8080?autostart&n=5&angles=90,90,90,90,90`

---

## 5. CLI 로그 생성기 (`pendulum-cli`)

GUI 없이 시뮬레이션을 실행하여 JSON 로그 파일 생성.

```bash
cargo run -p pendulum-cli -- --n 10 --time 100 --dt 0.01 --digits binary
```

**출력 형식 옵션 (`--digits`):**
- `decimal`: 소수점 십진수
- `hex`: IEEE 754 f64 → 16진수 (16자리)
- `binary`: IEEE 754 f64 → 이진수 (64자리)

---

## 6. PRNG 실험 (`pendulum-prng`)

물리 시뮬레이션을 실시간 실행하면서 좌표에서 비트를 추출, raw bytes를 stdout으로 끝없이 출력.

### 추출 모드

| 모드 | 방법 | 스텝당 출력 |
|------|------|------------|
| `mantissa` | f64 하위 32비트 추출 | 64비트/질점 |
| `xor` | 연속 프레임 좌표 XOR (전체 64비트) | 128비트/질점 |

### PractRand 검증 결과 (1MB)

| 모드 | 결과 | 원인 |
|------|------|------|
| mantissa | FAIL (편향) | 가수부 상위 비트가 고정적 |
| xor | FAIL (심각) | 지수부 동일 → XOR 상위 = 0, 세로 줄무늬 패턴 |
| /dev/urandom (참조) | PASS | - |

### 비트맵 시각화

`--bitmap <path>` 옵션으로 512×512 RGB PNG 생성. 3바이트(R,G,B)가 한 픽셀을 구성.

```bash
cargo run -p pendulum-prng --release -- --n 10 --mode mantissa --bitmap logs/bitmaps/prng_mantissa.png
```

`logs/bitmaps/` 에 저장된 결과:
- `prng_mantissa.png` — 컬러 노이즈, 눈으로는 랜덤 유사하나 PractRand FAIL
- `prng_xor.png` — 세로 줄무늬 패턴이 RGB에서 명확히 관찰됨
- `prng_urandom.png` — 균일 컬러 노이즈 (참조)

---

## 7. 향후 과제

- [ ] 비트 추출 개선: 하위 비트만 사용, double-XOR, 해시 후처리 등
- [ ] PractRand 통과하는 추출 방식 발견
- [ ] 통과 시 throughput 벤치마크
- [ ] 결과 논문/보고서 형태 정리

---

## 8. 빌드 환경

```bash
# WSL Fedora 시스템 패키지
sudo dnf install libxcb-devel libxkbcommon-devel libxkbcommon-x11-devel mesa-libGL-devel

# 빌드
cargo build --workspace --release

# 실행
cargo run -p pendulum-app          # 웹 뷰어 (http://localhost:8080)
cargo run -p pendulum-cli -- ...   # JSON 로그
cargo run -p pendulum-prng -- ...  # raw bytes → PractRand
```
