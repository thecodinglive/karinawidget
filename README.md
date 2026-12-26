# KarinaWidget

Rust + [egui/eframe](https://github.com/emilk/egui)으로 만든 데스크톱 플로팅 위젯입니다.
투명·프레임 없음·항상 위 창에 배경을 지운 인물만 띄웁니다. Tauri도 Electron도 아닌
순수 Rust 데스크톱 앱이며, **macOS와 Windows**를 지원합니다.

두 가지 모드가 있습니다.

- **video**: 짧은 영상을 프레임으로 쪼개 왕복(ping-pong) 루프로 재생
- **photos**: 사진 여러 장을 일정 간격으로 교체 (클릭 또는 단축키로 다음 사진)

> 이 저장소에는 영상·사진 같은 미디어 파일이 들어 있지 않습니다.
> 아래 절차로 직접 만든 아틀라스를 넣어야 빌드됩니다.

AI 에이전트로 이 저장소를 수정하려면 먼저 [AGENTS.md](AGENTS.md)를 읽으세요.
플랫폼별로 깨뜨리기 쉬운 지점과 검증 방법이 정리돼 있습니다.

## 조작

macOS에서는 `Option`, Windows에서는 `Alt` 키를 씁니다.

| 동작 | 방법 |
|---|---|
| 이동 | 드래그 |
| 크기 조절 | 스크롤 또는 오른쪽 아래 모서리 드래그 |
| 숨기기/보이기 | `Option/Alt+K` |
| 클릭 통과 켜기/끄기 | `Option/Alt+L` |
| 다음 사진 (photos 모드) | 클릭 또는 `Option/Alt+N` |
| 메뉴 | 우클릭 |

클릭 통과를 켜면 우클릭 메뉴도 닿지 않으므로, 끄려면 `Option/Alt+L`을 다시
눌러야 합니다. 단축키가 다른 앱과 겹쳐 등록에 실패한 환경에서는 작업
관리자(Windows)나 활동 모니터(macOS)에서 종료하세요.

## 준비물: 아틀라스와 설정

앱은 빌드 시점에 두 파일을 바이너리에 임베드합니다.

- `assets/atlas.webp` — 알파 채널이 있는 프레임 아틀라스 한 장
- `assets/config.toml` — 아틀라스를 어떻게 자르고 재생할지

### config.toml

동영상 모드 예시:

```toml
mode = "video"
frame_count = 152   # 아틀라스 안의 프레임 수
cols = 13           # 아틀라스 가로 칸 수
frame_w = 270       # 프레임 한 칸의 너비(px)
frame_h = 480       # 프레임 한 칸의 높이(px)
fps = 20
```

사진 모드 예시:

```toml
mode = "photos"
frame_count = 10
cols = 5
frame_w = 360
frame_h = 640
rotate_secs = 5     # 사진 교체 간격(초)
```

예제 파일이 `assets/config.video.toml.example`,
`assets/config.photos.toml.example`에 있습니다. 복사해서 값을 맞추세요.

```bash
cp assets/config.photos.toml.example assets/config.toml
```

### 아틀라스 만들기

프레임 PNG(알파 포함)들이 한 폴더에 있으면 `tools/make_atlas.py`가
아틀라스 WebP를 만들고, 그에 맞는 config 값을 출력합니다.

```bash
pip install pillow
python3 tools/make_atlas.py frames/ --cols 5 --out assets/atlas.webp
```

프레임 자체는 취향대로 준비하면 됩니다. 참고로 원본 제작 과정은 이랬습니다.

1. 영상에서 쓸 구간을 프레임으로 추출 (예: ffmpeg로 20fps)
2. 인물 세그멘테이션으로 배경 제거 (예: [rembg](https://github.com/danielgatis/rembg)의 `u2net_human_seg`)
3. 가장 큰 연결 요소만 남겨 뒤에 딸려온 다른 인물 조각 제거
4. 모든 프레임을 같은 크기로 정규화해 아틀라스로 합치기

사진 모드는 전신 사진마다 2~4번을 반복하면 됩니다.
개인용으로만 쓰고, 원본 사진·영상을 재배포하지 않는 것을 권장합니다.

## 빌드와 실행

Rust 1.95 이상이 필요합니다.

```bash
cargo run --release
```

### macOS

앱 번들로 만들려면:

```bash
./build-app.sh
open KarinaWidgetRust.app
```

직접 빌드한 앱이라 다운로드 격리 표시가 붙지 않아
"손상되었기 때문에 열 수 없습니다" 경고가 뜨지 않습니다.
다른 사람에게 파일로 보내면 격리 표시가 붙어 경고가 뜰 수 있습니다.

### Windows

`build-windows.bat`를 더블클릭하거나 명령 프롬프트에서 실행하면
`KarinaWidget.exe`가 만들어집니다.

```bat
build-windows.bat
```

기본 MSVC 툴체인으로 빌드하려면 Visual Studio Build Tools에서
"Desktop development with C++" 워크로드를 설치해야 합니다.
실행 파일은 서명돼 있지 않아, 다른 PC로 옮겨 실행하면 SmartScreen 경고가
뜰 수 있습니다. 콘솔 창 없이 위젯만 뜨고, 작업표시줄에는 아이콘이
생기지 않습니다.

## 구조

- `src/main.rs` — 전부. 투명 창, 아틀라스 UV 크롭 재생, 전역 단축키,
  Windows 전용 창 처리
- `assets/` — 아틀라스와 설정 (미디어는 gitignore 처리)
- `tools/make_atlas.py` — 프레임 PNG 폴더 → 아틀라스 WebP
- `build-app.sh` — macOS 앱 번들 만들기
- `build-windows.bat` — Windows 실행 파일 만들기
- `AGENTS.md` — 에이전트·개발자용 작업 안내

핵심은 세 가지입니다.

1. `ViewportBuilder`의 `transparent` + `decorations(false)` + `always_on_top`
2. `clear_color`를 완전 투명으로 반환하고 패널 프레임을 비우기
3. 영상 디코더 없이 아틀라스 텍스처 한 장을 UV로 잘라 프레임 재생

렌더러는 glow(OpenGL)로 고정돼 있습니다. eframe 기본값인 wgpu는 Windows에서
투명 창이 검게 나오기 때문입니다. 자세한 이유는 `AGENTS.md`를 보세요.

## 라이선스

MIT
