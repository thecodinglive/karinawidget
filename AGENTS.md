# AGENTS.md

이 저장소에서 작업하는 AI 에이전트와 개발자를 위한 안내입니다.
사용자용 설명은 `README.md`를 보세요. 이 문서는 코드를 고칠 때 깨뜨리기 쉬운
플랫폼 경계와 검증 방법을 정리합니다.

## 프로젝트 개요

- Rust + `eframe`/`egui`로 만든 macOS·Windows 데스크톱 플로팅 위젯입니다.
- 투명·프레임 없음·항상 위 창에 배경을 지운 인물만 띄웁니다.
- Tauri/Electron/WebView를 쓰지 않습니다. 렌더러는 `glow`(OpenGL)입니다.
- 영상 디코더가 없습니다. 알파 WebP 아틀라스 한 장을 텍스처로 올리고 UV로
  잘라 프레임을 재생합니다.
- 모드는 `video`(왕복 루프)와 `photos`(사진 로테이션) 두 가지입니다.
- 핵심 코드는 `src/main.rs` 하나에 있습니다. 작은 프로젝트이므로, 이유 없이
  모듈을 쪼개거나 프레임워크를 얹지 마세요.

## 절대 커밋하면 안 되는 것

이 저장소에는 미디어가 없습니다. 아래 파일은 로컬 빌드용이며 `.gitignore`
처리돼 있습니다.

- `assets/atlas.webp`
- `assets/config.toml`
- 원본 영상·사진, `frames/`
- 빌드 산출물(`target/`, `*.app`, `*.exe`)

앱은 `include_str!`/`include_bytes!`로 두 자산을 빌드 시점에 바이너리에
임베드합니다. 그래서 자산이 없으면 컴파일이 실패하는 것이 정상입니다.
컴파일만 확인할 때는 더미 자산을 만들되, 커밋 대상에 넣지 마세요.

```bash
python3 - <<'PY'
import base64, pathlib
pathlib.Path("assets/atlas.webp").write_bytes(
    base64.b64decode("UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==")
)
pathlib.Path("assets/config.toml").write_text(
    'mode = "video"\nframe_count = 1\ncols = 1\nframe_w = 1\nframe_h = 1\nfps = 20\n'
)
PY
cargo check --release
```

실제 아틀라스를 만드는 방법은 `README.md`와 `tools/make_atlas.py`를 보세요.
인물 사진·영상의 권리는 각 사용자에게 있습니다. 개인용 자산을 저장소나
릴리스에 올리지 마세요.

## 깨뜨리면 안 되는 설계 결정

### 렌더러는 glow로 고정

`Cargo.toml`은 `eframe` 기본 기능을 끄고 `glow`와 `default_fonts`만 켭니다.
현재 eframe 기본 렌더러인 wgpu로 바꾸지 마세요.

- wgpu의 기본 Windows DX12 프레젠테이션은 투명도를 지원하지 않아 검은
  사각형이 됩니다. DirectComposition 전환과 추가 Win32 처리가 필요합니다.
- `NativeOptions::renderer`도 `Renderer::Glow`로 명시돼 있습니다. 누군가
  wgpu 기능을 켜도 렌더러가 조용히 바뀌지 않게 하기 위해서입니다.
- Linux에서만 `x11`/`wayland` 기능을 추가로 켭니다. macOS·Windows 빌드에
  Linux 백엔드를 끌어오지 마세요.

### `logic`과 `ui`를 합치지 말 것

eframe 0.34+는 옛 `App::update`를 `logic`과 `ui`로 나눴습니다.

- 전역 단축키 액션 처리는 `logic`에 둡니다.
- 창이 숨겨진 동안에도 eframe은 제한된 주기로 logic 패스를 돌립니다.
  그래서 Windows에서 `Alt+K`로 숨긴 뒤 다시 보일 수 있습니다.
- 액션 처리를 `ui`로 옮기면, 숨겨진 창은 redraw를 받지 못해 다시 나타나는
  명령 자체를 처리하지 못할 수 있습니다.
- 숨겨진 동안에는 `request_repaint_after`를 계속 걸지 마세요. 보이지 않는
  창이 초당 여러 번 깨어나 CPU를 씁니다. 현재 코드는 보일 때만 다음
  프레임을 예약합니다.

### 투명 창의 세 가지 조건

하나라도 빠지면 배경이 검거나 희게 보일 수 있습니다.

1. `ViewportBuilder::with_transparent(true)` +
   `with_decorations(false)` + `with_always_on_top()`
2. `App::clear_color`가 `[0.0, 0.0, 0.0, 0.0]` 반환
3. `CentralPanel` 프레임을 `egui::Frame::NONE`으로 비우기

`with_has_shadow(false)`는 macOS용입니다. Windows 그림자는 아래 별도
처리가 담당합니다.

### Windows 전용 처리 (`setup_windows_window`)

`src/main.rs`의 `#[cfg(target_os = "windows")]` 함수는 장식이 아닙니다.
각 줄이 실제 Windows 동작 문제를 막고 있습니다.

- 파일 맨 위 `windows_subsystem = "windows"`: 콘솔 창이 뜨지 않게 합니다.
  대신 `eprintln!` 같은 stderr 출력은 사용자에게 보이지 않습니다. 단축키
  등록 실패를 사용자에게 알려야 한다면 다른 표시 방법이 필요합니다.
- `with_taskbar(false)`: 작업표시줄 버튼을 만들지 않습니다.
- `cc.winit_window()`으로 undecorated shadow 끄기: egui-winit가 Windows
  프레임 없는 창에 그림자를 요청하는데, 투명 위젯에서는 위쪽 1px 줄과
  옅은 테두리로 남습니다. 그림자를 끈 뒤 `SWP_FRAMECHANGED`로 프레임을
  다시 계산하게 해야 합니다.
- 클래스 배경 브러시를 검은색으로 설정: GDI redirection surface가 흰
  사각형으로 비치는 것을 막습니다. winit의 DWM blur-behind 설정 아래에서는
  검은색이 투명하게 취급됩니다.
- `DWMWA_BORDER_COLOR = DWMWA_COLOR_NONE`: Windows 11 테두리 색을 지웁니다.
  지원하지 않는 환경에서는 실패해도 무시합니다.
- 메뉴 표기는 Windows에서 `Alt+K/L/N`, macOS에서 `Option+K/L/N`입니다.
  실제 등록 수정자는 양쪽 모두 Alt/Option 키입니다.

Windows 의존성(`winit`, `windows-sys`, `raw-window-handle`)은
`target.'cfg(target_os = "windows")'.dependencies`에만 둡니다.
`winit` 버전은 eframe이 쓰는 winit 계열과 맞춰야 합니다. eframe을 올릴 때
`cargo tree`로 winit 버전을 확인하고 함께 조정하세요.

새 `unsafe` 코드는 Windows 창 처리처럼 꼭 필요한 곳에만, `SAFETY` 주석과
함께 추가하세요. HWND 수명과 포인터가 가리키는 값의 수명을 주석에 적어야
합니다.

### macOS 전용 처리

- `build-app.sh`가 `.app` 번들을 만들고 ad-hoc 서명합니다.
- `LSUIElement`가 Dock 아이콘을 숨깁니다. Windows의 `with_taskbar(false)`와
  같은 역할입니다.
- 직접 빌드한 앱에는 다운로드 격리 표시가 붙지 않습니다. 다른 사람에게
  zip으로 보내면 격리 표시가 붙어 "손상됨" 경고가 뜰 수 있습니다. 정식
  배포에는 Developer ID 서명과 공증이 필요합니다.

### 입력 처리의 함정

- 이동 드래그는 `drag_started_by(PointerButton::Primary)`로 시작합니다.
  모든 버튼으로 시작하면 우클릭 드래그가 컨텍스트 메뉴를 가로챕니다.
- 오른쪽 아래 36×36 모서리 드래그는 크기 조절, 그 밖의 드래그는 이동입니다.
  모서리 판정을 이동보다 먼저 해야 합니다.
- `StartDrag`는 창에 포커스가 있을 때만 동작합니다(egui-winit의 검사).
  클릭으로 포커스를 받지 않는 `WS_EX_NOACTIVATE` 같은 스타일을 함부로
  추가하면 드래그가 조용히 죽습니다.
- 클릭 통과를 켜면 우클릭 메뉴도 닿지 않습니다. 끄는 방법은 전역 단축키
  `Alt/Option+L`뿐입니다. 전역 단축키 등록이 실패한 환경에서는 작업
  관리자/활동 모니터로 종료해야 합니다. 이 탈출구를 없애는 변경은 하지
  마세요.
- 투명한 픽셀도 창의 사각형 안이면 클릭을 받습니다. 픽셀 단위 클릭
  통과는 현재 설계에 없습니다.
- 전역 단축키는 `GlobalHotKeyManager`를 앱 구조체에 보관해 수명을 유지해야
  합니다. 지역 변수로 만들었다 버리면 등록이 풀립니다. Windows에서는
  매니저를 만든 스레드에 Win32 메시지 루프가 돌아야 하며, 현재 코드는
  eframe 이벤트 루프 스레드에서 만듭니다.

## 빌드와 검증

Rust 1.95 이상이 필요합니다(eframe 0.38 요구사항).

```bash
cargo fmt --check
cargo clippy --release -- -D warnings
cargo check --release
```

다른 OS 타깃 컴파일 확인(링크와 실행 확인은 아닙니다):

```bash
rustup target add aarch64-apple-darwin x86_64-pc-windows-gnu
cargo check --release --target aarch64-apple-darwin
cargo check --release --target x86_64-pc-windows-gnu
```

실행 파일까지 만들려면:

- macOS: `./build-app.sh` → `KarinaWidgetRust.app`
- Windows: `build-windows.bat` → `KarinaWidget.exe`
  기본 MSVC 툴체인에서는 Visual Studio Build Tools의
  "Desktop development with C++" 워크로드가 필요합니다.
- 공통: `cargo run --release`

크로스 컴파일 성공은 그 OS에서 실제로 투명하게 뜨고 단축키가 먹는다는
뜻이 아닙니다. 특히 아래는 실기기에서만 확인할 수 있습니다.

### 수동 확인 체크리스트 (macOS·Windows 공통)

1. 배경이 투명하고 검은/흰 사각형, 테두리, 그림자, 위쪽 1px 줄이 없는가
2. 항상 위에 뜨고, Dock/작업표시줄에 아이콘이 없는가
3. 드래그 이동, 스크롤 크기 조절, 모서리 드래그 크기 조절이 되는가
4. 우클릭 메뉴가 열리고 메뉴의 단축키 표기가 OS와 맞는가
5. `Alt/Option+K`로 숨긴 뒤 같은 키로 다시 나타나는가
6. `Alt/Option+L` 클릭 통과를 켜고 다시 끌 수 있는가
7. photos 모드에서 클릭과 `Alt/Option+N`으로 다음 사진이 나오는가
8. Windows에서 콘솔 창이 뜨지 않는가
9. 다른 앱을 쓰는 중에도 전역 단축키가 먹는가
10. 숨긴 상태에서 CPU를 계속 쓰지 않는가

수정한 복사본이 여러 개면(저장소, 로컬 zip, 이미 보낸 파일) 전부 같은
수정을 적용하고 각각 확인하세요. 한쪽만 고친 상태로 "고쳤다"고 보고하지
마세요. 배포용 zip은 새로 풀어 내용물을 확인한 뒤 전달하세요. 코드가
요구하는 파일(`assets/config.toml` 등)이 패키지에 실제로 들어 있는지
봐야 합니다.

## 의존성 업그레이드 주의

- eframe/egui는 마이너 버전마다 깨지는 변경이 잦습니다. 올릴 때는
  changelog를 읽고, 위 체크리스트를 macOS·Windows 양쪽에서 다시 확인하세요.
  0.32 → 0.38 업그레이드에서 `update`가 `logic`/`ui`로 갈라진 것이
  대표적인 예입니다.
- `global-hotkey`는 플랫폼별 이벤트 루프 요구사항이 있습니다. 버전을
  올리면 Windows·macOS 양쪽에서 단축키 등록 방식을 다시 확인하세요.
- 바이너리 크기가 이 프로젝트의 자랑거리 중 하나입니다. 큰 의존성을
  추가하기 전에 정말 필요한지, 기능 플래그로 끌 수 있는지 보세요.

## 보고할 때

- 무엇을 바꿨는지, 어떤 명령으로 검증했는지, 실기기에서만 확인할 수 있어
  아직 확인하지 못한 것이 무엇인지 나눠서 적으세요.
- 컴파일 확인을 실행 확인처럼 말하지 마세요.
- 서명되지 않은 Windows 실행 파일은 SmartScreen 경고가, 다운로드한 macOS
  앱은 격리 경고가 뜰 수 있음을 사용자에게 알리세요.
