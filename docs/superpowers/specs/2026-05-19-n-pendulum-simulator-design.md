# N중진자 시뮬레이터 설계 문서

**작성일:** 2026-05-19  
**상태:** 승인됨  
**범위:** 시뮬레이션 + 시각화 + JSON 로그 (PRNG 실험은 후속)

---

## 1. 목적

N중진자(직렬 연결된 N개의 질점과 막대)의 운동을 실시간으로 시뮬레이션하고 시각화하는 데스크톱 앱. 각 질점의 물리 좌표를 JSON으로 기록하여, 추후 카오스 궤적 기반 PRNG 실험의 데이터 소스로 활용한다.

---

## 2. 프로젝트 구조

Cargo workspace로 구성한다.

```
pendulum/
├── Cargo.toml              # workspace 정의
├── README.md               # 프로젝트 비전 + PRNG TODO
├── logs/                   # 시뮬레이션 JSON 로그 (.gitignore)
├── crates/
│   ├── pendulum-physics/   # 순수 물리 라이브러리
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── lagrangian.rs
│   │       └── integrator.rs
│   └── pendulum-app/       # eframe GUI 앱
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── app.rs
│           ├── ui.rs
│           ├── canvas.rs
│           └── logger.rs
```

**크레이트 경계:**
- `pendulum-physics`: GUI 의존성 없음. 외부 의존성 없음 (순수 Rust 수학).
- `pendulum-app`: `pendulum-physics`, `eframe`, `serde`+`serde_json`, `chrono`에 의존.

---

## 3. 물리 엔진 (`pendulum-physics`)

### 3.1 핵심 타입

```rust
pub struct PendulumSystem {
    pub n: usize,           // 질점 개수
    pub lengths: Vec<f64>,  // 각 막대 길이 (cm)
    pub masses: Vec<f64>,   // 각 질점 질량 (kg)
    pub g: f64,             // 중력가속도 (기본 980.0 cm/s²)
}

pub struct State {
    pub theta: Vec<f64>,    // 각도 (rad, 연직 아래 = 0)
    pub omega: Vec<f64>,    // 각속도 (rad/s)
}
```

### 3.2 운동 방정식 (Lagrangian)

일반화 좌표 θ₁…θₙ에 대해:

```
M(θ) · θ̈ = f(θ, θ̇)
```

- `M(θ)`: N×N 질량 행렬 (관성 텐서). 매 스텝 재계산.
- `f(θ, θ̇)`: 중력 토크 + 코리올리/원심력 항.
- `lagrangian.rs`에서 M과 f를 계산, 가우스 소거로 θ̈ = M⁻¹f 산출.

N≤20 범위에서 자체 가우스 소거로 충분. 별도 선형대수 크레이트 불필요.

### 3.3 RK4 적분기

```rust
pub fn step(system: &PendulumSystem, state: &State, dt: f64) -> State
```

- 고정 스텝 dt = 0.001초 (1ms).
- 프레임당 ~16 물리 스텝 (60fps 기준). 물리 정확도와 프레임레이트 분리.

### 3.4 좌표 변환

```rust
pub fn positions(system: &PendulumSystem, state: &State) -> Vec<(f64, f64)>
```

- θ 배열 → 각 질점의 (x, y) 물리 좌표 (cm). 고정점 = (0, 0), y 아래쪽 양수.

---

## 4. GUI 앱 (`pendulum-app`)

### 4.1 앱 상태 머신

```
Setup → Running → Paused
  ↑        ↓         ↓
  ←←← Reset ←←←←←←←←
```

- **Setup**: 파라미터 입력 + 마우스 드래그로 초기 자세 설정.
- **Running**: 시뮬레이션 진행. 시작 버튼이 일시정지 버튼으로 변경.
- **Paused**: 시뮬레이션 멈춤. 재개 또는 리셋 선택.

### 4.2 UI 레이아웃 (`ui.rs`)

**왼쪽 사이드 패널:**
- N 입력 (정수, 1~20)
- 동적 입력 칸: 막대 길이 (cm, float), 질점 질량 (kg, float), 초기 각도 (°, float). 초기 각속도는 항상 0으로 고정 (입력 불필요).
- 궤적 모드 토글: 페이드아웃 / 무한 누적
- 버튼: 시작 / 일시정지 / 리셋

**오른쪽 캔버스:**
- 진자 시각화 영역

### 4.3 캔버스 렌더링 (`canvas.rs`)

- egui `Painter`로 커스텀 2D 그리기.
- 고정점: 캔버스 상단 중앙.
- 막대: 선분. 질점: 원.
- 궤적 색상: HSL 색상환에서 균등 분배 (hue = i × 360/N).
- 페이드아웃 모드: 최근 5초 분량 유지, 오래된 점은 alpha 감소.
- 무한 누적 모드: 모든 점 유지, alpha 100%.
- 좌표 변환: 물리 좌표(cm) → 픽셀. 스케일 팩터는 캔버스 크기에 맞게 자동 계산.

### 4.4 마우스 드래그 (Setup 상태)

- 질점 클릭 → 해당 질점 "잡힘".
- 드래그 → 해당 막대 각도가 마우스 위치에 따라 변경.
- 하위 질점들은 현재 각도 유지하며 따라감.
- 드래그 중 각도 입력칸 실시간 동기화.

---

## 5. 로깅 (`logger.rs`)

### 5.1 파일 형식

- 파일명: `logs/{YYYYmmDD-HHmmSS}.json` (시뮬레이션 시작 시각 기준)
- 내용: JSON 배열

```json
[
  {"time": "2026-05-19T14:45:30.016", "node1": [120.5, -300.2], "node2": [85.3, -450.1]},
  {"time": "2026-05-19T14:45:30.033", "node1": [121.0, -299.8], "node2": [86.1, -449.5]}
]
```

- 좌표: 물리 좌표 cm, 고정점 기준 (x: 오른쪽 양수, y: 아래쪽 양수).
- 키: `node1`, `node2`, … `nodeN` (1-indexed).

### 5.2 저장 전략

- 매 프레임 레코드를 `Vec<serde_json::Value>` 메모리 버퍼에 추가.
- 시뮬레이션 종료(리셋) 시 전체 배열을 파일에 flush.
- 60fps × 10분 = 36,000 레코드, ~3.6MB. 30분에도 ~10MB. 메모리 문제 없음.

---

## 6. 에러 처리

| 상황 | 대응 |
|------|------|
| 로그 파일 생성 실패 | UI 경고 표시, 시뮬레이션은 로그 없이 계속 |
| 물리 발산 (NaN/Inf) | 자동 일시정지 + "수치 발산 감지" 메시지 |
| 잘못된 입력 (길이 0, 질량 0 등) | 시작 버튼 비활성화 + 해당 필드 빨간색 강조 |

---

## 7. 테스트 전략

### `pendulum-physics` (자동화):
- 단진자(N=1) 소각도 근사: 주기 ≈ 2π√(L/g)와 시뮬레이션 결과 비교 (오차 < 1%)
- 에너지 보존: 초기 에너지 대비 1000스텝 후 드리프트 < 0.1%
- 좌표 변환: θ=0 → 질점이 고정점 바로 아래, θ=π/2 → 수평

### `pendulum-app` (자동화):
- 로거: 시작/종료 사이클 후 JSON 파일이 유효한 배열인지 검증
- 상태 머신: Setup→Running→Paused→Reset 전이 유닛 테스트

### GUI (수동):
- 시각적 동작 확인은 수동 테스트

---

## 8. 의존성

| 크레이트 | 용도 | 크레이트 위치 |
|---------|------|-------------|
| `eframe` 0.31.x | GUI 프레임워크 | pendulum-app |
| `serde` 1.x | 직렬화 | pendulum-app |
| `serde_json` 1.x | JSON 출력 | pendulum-app |
| `chrono` 0.4.x | 타임스탬프, 파일명 | pendulum-app |

`pendulum-physics`: 외부 의존성 없음.

---

## 9. 빌드 환경

WSL (Fedora) 시스템 패키지:

```bash
sudo dnf install libxcb-devel libxkbcommon-devel mesa-libGL-devel
```

---

## 10. 향후 계획 (이 spec 범위 밖)

- `crates/pendulum-prng/`: N중진자 좌표 로그를 입력으로 받아 PRNG 비트열을 생성하는 실험 크레이트. `pendulum-physics`를 재사용하거나 JSON 로그를 직접 소비.
- README.md에 TODO로 기재.
