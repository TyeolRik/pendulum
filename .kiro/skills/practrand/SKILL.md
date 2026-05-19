---
name: practrand
description: >
  PractRand 랜덤성 테스트 실행 및 결과 해석 가이드.
  pendulum-prng 출력을 PractRand에 파이프하여 통계적 랜덤성을 검증할 때 사용.
---

## 환경

- 패키지: `practrand-0.951-12.fc42.x86_64`
- 바이너리: `/usr/bin/practrand-RNG_test`
- 설치: `sudo dnf install practrand`

## 사용법

```bash
# 기본 (무한 스트림, Ctrl+C로 중단)
cargo run -p pendulum-prng --release -- --n 10 --mode mantissa | practrand-RNG_test stdin

# 특정 크기만 테스트 (head로 제한)
cargo run -p pendulum-prng --release -- --n 10 --mode mantissa | head -c 1M | practrand-RNG_test stdin

# /dev/urandom 참조 테스트
head -c 1M /dev/urandom | practrand-RNG_test stdin
```

## PractRand 출력 해석

- `PASS` — 해당 크기까지 통계적 이상 없음
- `unusual` — 약간 의심스러운 값 (단독으로는 FAIL 아님)
- `suspicious` — 강한 의심, 더 많은 데이터에서 확인 필요
- `FAIL` — 통계적으로 랜덤이 아님 (p-value 극단)
- `FAIL!!!!` — 느낌표 수 = 심각도 (많을수록 치명적)

## 주요 테스트 항목

| 테스트 | 감지 대상 |
|--------|-----------|
| BCFN | 바이트 빈도 상관관계 |
| FPF | 부동소수점 패턴 |
| BRank | 비트 행렬 랭크 (선형 의존성) |
| DC6 | 분포 균일성 |
| Gap-16 | 특정 값 사이 간격 분포 |
| [Low1/8]BCFN | 하위 비트만 분리 테스트 |

## pendulum-prng 모드별 예상 결과

| 모드 | 예상 | 원인 |
|------|------|------|
| mantissa | FAIL | f64 하위 32비트라도 상위 가수부 비트가 좌표 크기에 의해 고정적 |
| xor | FAIL (심각) | 지수부가 프레임 간 동일 → XOR 상위 비트 = 0 |

## 개선 방향

- 하위 N비트만 추출 (N=8~16)
- SHA-256 등 해시 후처리
- 여러 질점의 비트를 XOR 결합
- Von Neumann debiasing
