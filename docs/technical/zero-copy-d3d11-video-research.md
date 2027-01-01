# Zero-Copy D3D11VA + DirectComposition Video Backdrop Research

Date: 2027-01-01
Target: Discord Phoenix `2.0.102170` (Windows x64)

## 1. Current Bottleneck (Measured on Symphony 1080p & 2160p)

- **1080p (`1920x1080 -> 1271x720`, Symphony)**:
  - Baseline (`RGB32`): `14.30s / 10s` (`8.94%` total CPU / `143%` 1-core), WS `164.9 MB`, Priv `313.0 MB`.
    - Main UI thread (`0x82B7` full GPUI rebuild): **56.2%** of 1 core.
    - Video decode thread (MF + CPU downscale/FX): **46.9%** of 1 core.
  - After `MF_MT_FRAME_SIZE` test (reverted due to 2160p aspect/split bug) + AccessKit 100ms coalesce + LUT + blur opt: `10.84s / 10s` (`6.78%` total CPU).
- **2160p (`3840x2160 -> 1280x720`, Symphony)**:
  - `RGB32` (`stride=15360`): `20.25s / 10s`, Priv `450.0 MB`, `13.6 fps`.
  - `NV12` (`stride=3840`, direct BT.709/601 downscale): `14.92s / 10s` (**-26% CPU**), Priv `349.6 MB` (**-100 MB RAM**).

Conclusion: Even with optimized CPU `NV12 -> BGRA`, two fundamental ceilings remain:
1. CPU pixel readback + scaling/color conversion (~35–47% of 1 core at 4K).
2. `WM_GPUI_FORCE_RENDER_102170` (`0x82B7`) rebuilding the entire Discord GPUI element tree + layout + paint on every video frame (~50–56% of 1 core).

## 2. How Wallpaper Engine / ChalzWall / Lite Wallpaper Achieve <1% CPU on 4K

1. **Zero-Copy Hardware Decode (`IMFDXGIDeviceManager` + `D3D11_CREATE_DEVICE_VIDEO_SUPPORT`)**:
   - Create/share an `ID3D11Device` with `D3D11_CREATE_DEVICE_VIDEO_SUPPORT` and enable multithread protection (`ID3D10Multithread::SetMultithreadProtected(TRUE)`).
   - Wrap it via `MFCreateDXGIDeviceManager` + `ResetDevice(device, reset_token)`.
   - Pass it to `IMFSourceReader` via `MF_SOURCE_READER_D3D_MANAGER` (`IMFAttributes::SetUnknown`).
   - Hardware MFTs (H.264 / HEVC / VP9 / AV1) emit GPU-resident `ID3D11Texture2D` (`NV12`/`P010`) accessed via `IMFDXGIBuffer::GetResource` + `GetSubresourceIndex` — **0 CPU readback**.
2. **GPU Color Conversion & Scaling (`ID3D11VideoDevice` + `ID3D11VideoContext::VideoProcessorBlt`)**:
   - Converts `NV12/P010` to `BGRA/RGBA` and performs scaling, mirroring, and color adjustment entirely on the GPU Video Processor engine.
   - Optional HLSL pixel shader pass for blur/bloom/tint/vignette on the GPU.
3. **Decoupled Presentation (`DirectComposition` + `IDXGISwapChain1`)**:
   - Use `IDXGIFactory2::CreateSwapChainForComposition` (`DXGI_SWAP_EFFECT_FLIP_DISCARD` / `FLIP_SEQUENTIAL`, `DXGI_FORMAT_B8G8R8A8_UNORM`, `DXGI_ALPHA_MODE_PREMULTIPLIED` or `IGNORE` for opaque bottom layer).
   - Mount the video swapchain on a `IDCompositionVisual` **behind** Discord's UI composition visual (or draw into Discord's `DirectXAtlas` `ID3D11Texture2D` via `VideoProcessorBlt` + `OpenSharedResource` when a single-texture path is needed).
   - **Zero `0x82B7` GPUI rebuilds** when only the video frame changes: Discord UI stays at 0% CPU when idle while 4K video updates smoothly in DWM from VRAM.
4. **References**:
   - Microsoft Learn: Supporting Direct3D 11 Video Decoding in Media Foundation (`IMFDXGIDeviceManager`, `MF_SOURCE_READER_D3D_MANAGER`, `ID3D11VideoProcessorBlt`).
   - DirectComposition + `CreateSwapChainForComposition` flip-model layering (`DXGI_ALPHA_MODE_PREMULTIPLIED`).
   - Pure-Rust reference designs: `lite-wallpaper` (DXVA `NV12` + `D3D11VideoProcessor` + `FLIP_DISCARD`) and `ChalzWall` (`IMFMediaEngine` + D3D11 DXVA + DirectComposition).

## 3. Recommended Migration Path in PhoenixVencord

- **Phase 1 (Immediate zero-copy GPU decode + atlas blit)**:
  - Add a new `d3d11_video.rs` module using `IMFDXGIDeviceManager` + `ID3D11VideoDevice` + `ID3D11VideoProcessorBlt`.
  - Keep existing `video_backdrop.rs` CPU `NV12` path as automatic fallback if D3D11VA/VideoProcessor is unavailable.
- **Phase 2 (DirectComposition bottom layer, eliminating `0x82B7`)**:
  - **Observed via IDA MCP on Discord Phoenix `2.0.102170` (2027-01-01)**:
    - `DCompositionCreateDevice` IAT `0x1aecc280` (caller RVA `0x12e68f96`) and `DCompositionCreateDevice3` IAT `0x1aecc288` (caller RVA `0x12e68dd4`, wrapper `sub_152E68D90`).
    - `sub_151A04440` (`[0x11a04440, 0x11a04b7a)`, decompiled to `local/notes/create_swapchain_comp_11a04440_mcp.c`):
      - `a1` is `DirectXRenderer` (`rcx`).
      - `a1[682]` (`+5456`) holds the devices bundle (`sub_151A2BC00` locks/extracts `IDXGIFactory2` + `ID3D11Device` + `ID3D11DeviceContext`).
      - `a1[419..425]` (`+3352..+3400`) caches the HDR/compose texture & state bundle returned by `sub_152E666E0` (`local/notes/sub_152e666e0_mcp.c`).
      - `a1[355..360]` (`+2840..+2872`) stores the active media-layer `CreateSwapChainForComposition` handle (`sub_1519D4D30`, `IDXGIFactory2` vtable offset `0xC0` = slot `24`, `local/notes/sub_1519d4d30_mcp.c`) + size (`+2880`/`+2884`).
      - `a1[369]` (`+2952`) tracks the composition slot state.
  - Hardware `VideoProcessorSetStreamFilter` (`BRIGHTNESS=0`, `CONTRAST=1`, `SATURATION=3`) is now wired into `d3d11_video.rs::convert_dxgi_buffer_to_bgra_with_filters()` so CPU skips those 3 filters whenever D3D11VA is active.
  - **Verified Live & Reverted (2027-01-01)**:
    - Creating a dedicated `WS_CHILD | WS_DISABLED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE` child HWND placed at `HWND_BOTTOM` eliminated `0x88980800` (`DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`) and dropped CPU to `1.49%` (`3.58s / 15s`, Priv `575.5 MB`).
    - **Root Cause of White/Gray Screen (Why DComp was Reverted)**: Discord Phoenix (`2.0.102170`) renders its main GPUI UI onto a retained `IDCompositionVirtualSurface` (`CreateSurfaceFactory` -> `CreateVirtualSurface` -> `BeginDraw`/`EndDraw`), not a simple transparent swapchain. `Surface::EndDraw` writes opaque background pixels (`A=255`, e.g. `[33, 25, 20, 255]` / `[122, 120, 120, 255]`) that completely occlude any `IDCompositionVisual` placed beneath it in DWM, while `overlay_host.rs` had disabled the GPUI backdrop image when DComp was active.
    - **Resolution**: Reverted all DComp hooks/swapchain/child-HWND code and standardized on **Phase 1 D3D11VA + `ID3D11VideoProcessorBlt` + double-buffered `staging_tex[2]` + `DirectXAtlas`** (`PV_VIDEO_DCOMP` removed), plus periodic `trim_process_working_set()`, `PINGPONG_MAX_BYTES = 16 MiB`, and streaming media import/apply.
- **Phase 3 (Re-benchmark Symphony 2160p after DComp Revert & Low-RAM Pass, 2027-01-01)**:
  - `3840x2160 -> 1280x720` (`symphony.mp4`, `unfocused_low_fps = false`, 63.08s steady-state across all isolated `Discord.exe` processes):
    - **System CPU**: `5.86%` (`59.17s / 63.08s` across 16 logical CPUs, vs `13.83%` SW NV12 **-58%**).
    - **Memory**: Main process `WS 161.6 MB` / `Priv 653.2 MB`; Total `WS 732.9 MB` (down from `1015.8 MB`, **-28% WS**) / `Priv 675.5 MB`.
    - **GPU**: `7.19%` average utilization (`Get-Counter \GPU Engine(*)\Utilization Percentage`).
    - **FPS & Upload**: `15.9–27.4 fps` (~`16.6 fps` steady-state), `avg_up_us = 260–268 us` (`~0.26 ms` per 720p tile upload).
- **Phase 4 (FPS 鎖定 30.0 fps 與 2x2 融合模糊／微秒節拍優化, 2027-01-01)**:
  - **根因定位**：
    - `win32_input.rs` 的 `post_ui_redraw_from_worker_inner` 原有 `12–28 ms` 自適應下限與 `4 ms` `SKIP_GAP` 過濾會與 `33.33 ms` 節拍互鎖或無重試丟幀，導致有效上傳降至 `15.9–27.4 fps`。
    - `video_backdrop.rs` 原以毫秒 `Duration::from_millis` 量化 `30 fps` 為 `33 ms`，且全解析度（1280x720）雙 pass 模糊＋獨立 LUT pass 耗時 `8.0–8.9 ms`。
  - **實作優化**：
    - `win32_input.rs`：移除 `SKIP_GAP` 與人工下限（`UI_REDRAW_POSTED` 已保證至多 1 個 `0x82B7` 在途），新增 `find_self_main_hwnd()` 後備與 `duration_ms == 0` 時 8 ms 重試。
    - `video_backdrop.rs`：改為微秒精準節拍 `target_frame_interval_us()`（`33,333 us`），並於 `radius >= 3`（非 bloom）採 **2x2 降採樣（`u32` packed 讀取）＋ L2 快取雙 pass 模糊＋2 像素成對雙線性升採樣融合 256-entry LUT**，將 `fx_avg_ms` 從 `8.0–8.9 ms` 降至 `4.3–4.6 ms`。
  - **隔離實測（`3840x2160 -> 1280x720`, `symphony.mp4`, `PV_NO_ACTIVATE=1`, `unfocused_low_fps = false`）**：
    - **FPS**：由 `15.9–27.4 fps` 穩定提升至 **`28.6–30.0 fps`**（穩態可達 **`30.0 fps`**，`avg_up_us = 243 us`）。
    - **資源佔用**：整機 CPU **`5.99%`**、PID 過濾 GPU **`7.34%`**、總 WS **`750.9 MB`** / Private **`586.1 MB`**（2 個程序）。
- **Phase 5 (Route B: Direct Cached-Scene Replay + `0x82B7` Wake-Storm Fix, 2027-01-01)**:
  - **Baseline decomposition (observed, `local/notes/bench_baseline_timing.log`, 4K Symphony, 4 s windows)**:
    - `0x82B7` (`WM_GPUI_FORCE_RENDER_102170`) heavy bucket (10–30 ms): exactly ~120 calls / 4 s (~1 per video frame) at ~22–28 ms each => ~2.7 s of 4 s wall on the UI thread (~67% of one core). `draw_calls=120`, `draw_avg_us ≈ 550–610 us` only, so the GPUI scene rebuild/layout/paint dominates.
    - Cheap `<200 us` bucket: thousands of calls (~45 ms total / 4 s) caused by a self-inflicted feedback storm — `notify_force_render_completed` unconditionally re-posted `0x82B7` whenever `has_pending_frame()` was true, so an empty/cheap render immediately queued another wake until a heavy render consumed the frame (`fr_own == fr_calls` confirmed every wake was our own post).
    - Baseline totals: CPU `5.58%` total16 (`89.2%` single), GPU `7.98%`, WS `711.8 MB`, Priv `587.7 MB`, FPS `29.7–30.1`.
  - **IDA MCP call chain (observed, `local/notes/dx_draw_caller_102170.c`, `dx_renderer_draw_102170.c`, `events_idle_frames_102170.c`, `guild_video_re.c`)**:
    - `sub_14F0A4CA0` → `sub_1519FCA50` → `sub_1519F1660(renderer, scene, flag)` → `sub_1519F6820(renderer, scene, flag)` (`DirectXRenderer::draw`, RVA `0x119f6820`).
    - `sub_1519F1660` (RVA `0x119f1660`, base `0x180000000`) validates swapchain/DComp/display/scene state and calls `sub_1519F6820`; the scene pointer is stable across frames while only the video atlas tile changes.
    - Real wndproc `sub_14F071FF0` routes `0x82B7` (33463) to `sub_14F071FF0(a1, hwnd, 1)` with a re-entrancy guard at `*(*(a1+6680)+160)`.
  - **Implementation (`crates/pv-loader/src/video_atlas_sink.rs`, `embedded/pages/win32_input.rs`, `embedded/gpui.rs`, `embedded/pages/mod.rs`, `video_backdrop.rs`)**:
    - New private message `WM_PV_VIDEO_DIRECT_DRAW = 0x805A`; per-frame video worker now calls `request_video_frame_redraw()` (registered poster `post_video_frame_redraw_from_worker`), preferring the direct message and falling back to `0x82B7`.
    - UI-thread handler calls `try_direct_scene_draw()` → `sub_1519F1660(renderer, cached_scene, flag)` directly, skipping GPUI scene rebuild/layout/paint. `sub_1519F6820` still uploads the pending atlas tile (`ok=1`), and `render_ok=true` is logged at install after verifying the `sub_1519F1660` prologue.
    - `PENDING_SEQ` increments on every `submit_frame_swap`; `notify_force_render_completed(duration_us, seq_start)` only re-posts if a **newer** frame arrived during the render (`pending_seq() != seq_start`), eliminating the cheap-wake storm.
    - Safety guards for direct replay: build must be `V2_0_102170`; `RENDER_SCENE_ADDR` prologue-verified; `DIRECT_SCENE_VALID`; renderer/scene non-null; device at `renderer+5456` non-null; viewport `(renderer+5644/+5648)` must match cached `vp` (`1264x892`); `TILE_BOUND`; `PENDING_READY`; not minimized; not in `WM_ENTERSIZEMOVE`; no user input in last 180 ms; no pending studio live apply; no pending custom animation frame. Otherwise fall back to full `0x82B7`.
    - `DIRECT_SCENE_VALID` is invalidated on `WM_SIZE` and after a failed direct draw; the next real GPUI render refreshes renderer/scene/viewport.
    - Diagnostic counters added to `[video-sink]` log: `direct=calls/fails`, `dpost` 22-slot vector `[direct_posted, fallback, skipped_input, busy, post_fail, direct_ok, direct_skip, direct_fail | skip_iconic, skip_sizemove, skip_input, skip_studio, skip_anim, skip_build, skip_direct_block | block codes 1..7]`.
  - **Benchmark (observed, `local/notes/bench_direct_final.log` / `.out.txt`, `bench_video_iso.ps1 -SampleSec 30 -WarmupFrame 240`)**:
    - CPU **`1.40%` total16** (`22.4%` single-core, `7.50 s / 33.46 s`) vs baseline `5.58%` (**-75%**).
    - GPU `7.83%` avg (`8.09%` max), WS `705.1 MB`, Priv `592.4 MB`.
    - FPS steady **`30.0 fps`**; `direct=119–120/0` per 120 frames, `fr_calls=0` in nearly all windows (1–5 fallback wakes only around startup), zero direct failures.
    - Remaining CPU is dominated by the video worker's CPU post-processing (`apply_video_effects_inplace` half-res blur + fused 3:1 upsample/LUT) plus hardware decode management, not the UI thread.
  - **Edge-case validation (observed, `local/tools/test_direct_resize.ps1`, output `local/notes/test_direct_resize.out.txt`)**:
    - Resizing the isolated window to 80% and back without activation (`SWP_NOZORDER | SWP_NOACTIVATE`) triggered `WM_SIZE` invalidation and exactly one fallback `0x82B7` wake, then direct replay recovered (`direct=119/0`, `fr_calls=1`, `fps=30.0`); process stayed alive and no crash/exit was logged.
  - **Tests/build**: `cargo test -p pv-core -p pv-loader` => 28 + 148 passed; release `pv_loader.dll` `14,858,240` bytes (`SHA-256 9F8A4F7B681FC8F36F2E0ED893274CD9EB6F6C4D0B60CE74E23C45C5DBC24730`), `pv-launcher.exe` / `PhoenixVencord.exe` / `PhoenixVencord-Setup.exe` `36,815,872` bytes (`SHA-256 B999D1602FE12CAF437265968D5ED64E0CB48717700B3995A5B0270AB7BF6F2C`), synced to `local/`.
