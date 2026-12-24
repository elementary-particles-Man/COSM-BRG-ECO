# Xwin Adapter (skeleton)

Windows の描画系（GDI / DirectX / OpenGL）を **Vulkan 命令に統一**し、
受け口（Sink）に順序を保ったまま渡すアダプタの骨格。

Vulkan は描画系ではなく GPU レンダリング基盤であり、Xwin が取り込む側である。
アダプタは全ネイティブ描画呼び出しを Vulkan 命令へ翻訳し、Xwin へは
Vulkan のみを渡す。

## 設計原則

- **Xwin は確定ではない。** Xwin を特別扱いしない。`Sink` trait を介して
  Xwin / X11 / フレームバッファ等を差し替え可能にする。
- 描画系は `DrawingSource` に列挙し、新しい API はここに追加する。
  Sink の実装は描画系を知らない。
- API キーは不要（Windows ローカル描画の変換層）。認証情報は受け口側の
  設定で扱う。

## 状態

- 骨格のみ。Windows 実機での GDI/DirectX/OpenGL フック、
  および Xwin プロトコル実装は未着手。
- 受け口（DISPLAY / サーバ）は未決定。

## 検証

```sh
cargo test --manifest-path xwin-adapter/Cargo.toml
```

## Xwin 側の修正（方針）

- `src/xwin.rs`: Xwin DDX への Vulkan プレゼンテーションエンジン契約。
- GDI シャドウエンジン（`winshadgdi.c`）の `BitBlt` 経路を
  `XwinAdapter::draw` → Vulkan 命令 → `VulkanPresentEngine::present` に置換する。
- C 側 `hw/xwin/` のパッチは別リポジトリ（X.Org / VcXsrv）で行う必要があり、
  本リポジトリでは Rust 側の境界契約とテストのみを実装した。
