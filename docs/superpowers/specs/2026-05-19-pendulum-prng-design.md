# pendulum-prng 설계 문서

**작성일:** 2026-05-19  
**상태:** 승인됨

## 목적

N중진자 물리 시뮬레이션을 실행하면서 좌표에서 비트를 추출해 raw bytes를 stdout으로 끝없이 출력하는 CLI 도구. `cat /dev/urandom` 처럼 동작하며, PractRand나 dieharder에 파이프하여 랜덤성 검증 가능.

## 사용법

```bash
# mantissa 모드, 10중진자, 마지막 질점
./pendulum-prng --n 10 --mode mantissa | dieharder -a -g 200

# xor 모드
./pendulum-prng --n 10 --mode xor | PractRand stdin

# 특정 질점 선택
./pendulum-prng --n 10 --mode mantissa --node 5,7,10

# 커스텀 물리 파라미터
./pendulum-prng --n 5 --mode xor --lengths 100,80,60,40,20 --angles 90,45,120,60,30
```

## CLI 인자

| 인자 | 필수 | 기본값 | 설명 |
|------|------|--------|------|
| `--n` | 예 | - | 질점 개수 (1~20) |
| `--mode` | 아니오 | `mantissa` | 비트 추출 방식: `mantissa`, `xor` |
| `--node` | 아니오 | 마지막 질점 | 추출할 질점 번호(들), 콤마 구분 (1-indexed) |
| `--lengths` | 아니오 | 모두 100.0 | 막대 길이 cm, 콤마 구분 |
| `--masses` | 아니오 | 모두 1.0 | 질량 kg, 콤마 구분 |
| `--angles` | 아니오 | 모두 90.0 | 초기 각도 °, 콤마 구분 |
| `--dt` | 아니오 | 0.001 | 물리 스텝 크기 (초) |

## 비트 추출 방법

### mantissa 모드

각 선택 질점의 x, y 좌표(f64)에서 가수부 bit 10~45 (36비트)를 추출.

- 스텝당 출력: 36비트 × 2좌표 × 선택질점수 = 72비트/질점/스텝
- 상위 비트(0~9)는 값의 크기에 의해 고정적이므로 제외
- 하위 비트(46~51)는 수치 정밀도 한계로 편향 가능하므로 제외

### xor 모드

이전 프레임과 현재 프레임의 좌표(f64의 전체 64비트)를 XOR.

- 스텝당 출력: 64비트 × 2좌표 × 선택질점수 = 128비트/질점/스텝
- 첫 프레임은 버림 (XOR 대상 없음)
- 값이 천천히 변하면 상위 비트가 0이 되므로, mantissa보다 낮은 품질 가능성 있음

## 출력

- raw bytes를 stdout으로 출력
- 비트가 8의 배수로 쌓이면 즉시 바이트로 write
- 버퍼링: BufWriter로 stdout 감싸서 I/O 오버헤드 최소화
- Ctrl+C (SIGINT/SIGPIPE)로 종료. SIGPIPE는 조용히 종료 (파이프 닫힐 때).

## 구조

```
crates/pendulum-prng/
├── Cargo.toml    # deps: pendulum-physics, clap
└── src/
    └── main.rs
```

workspace `Cargo.toml`의 members에 추가.

## 의존성

| 크레이트 | 용도 |
|---------|------|
| `pendulum-physics` | 물리 엔진 |
| `clap` 4.x (derive) | 인자 파싱 |

serde/chrono 불필요 — raw bytes만 출력하므로.
