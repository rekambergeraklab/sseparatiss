# Separatisme

A lightweight desktop GUI for [**audio-separator**](https://github.com/karaokenerds/python-audio-separator) — split any song into vocals, drums, bass, and other stems with one click. Built in Rust with [`egui`](https://github.com/emilk/egui) / `eframe`.

![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange?logo=rust)
![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-blue)
![License](https://img.shields.io/badge/License-MIT-green)
![Status](https://img.shields.io/badge/Status-Active-brightgreen)

---

## ✨ Features

- 🎨 **Clean, dark-themed GUI** — no terminal juggling required.
- 🎵 **4 built-in models** — pick between karaoke vocals, best-quality Roformer, or the lighter/heavier Demucs stem separators.
- ⚡ **GPU (NVIDIA CUDA) or CPU mode** — toggle per run.
- 📜 **Live log streaming** — every line of `audio-separator` output is shown in the built-in console.
- 🧪 **Automatic backend check** — the app verifies `audio-separator` is installed and reports its version on startup.
- 📂 **Native file dialogs** — pick your input audio and output folder with the OS picker.
- 🖥️ **Cross-platform** — Windows, macOS, and Linux via `eframe`.

---

## 🖼️ Screenshot

> *(Drag a screenshot into `assets/screenshot.png` and it will appear here:)*
>
> `![Separatisme UI](assets/screenshot.png)`

---

## 🧠 How It Works

Separatisme is a thin, friendly front-end that shells out to the `audio-separator` CLI. It runs a subprocess like:

```bash
audio-separator "<input>" \
  --model_filename <model> \
  --output_dir "<output>" \
  --demucs_segment_size 15 --demucs_shifts 0 --demucs_overlap 0.25 \
  --mdx_hop_length 1024 --mdx_segment_size 256 --mdx_overlap 0.25 --mdx_batch_size 1 \
  --vr_batch_size 1 --vr_window_size 512 --vr_aggression 5 --vr_post_process_threshold 0.2
```

- **CPU mode** simply sets `CUDA_VISIBLE_DEVICES=-1` for the child process, so PyTorch falls back to CPU without any code patching.
- **stdout + stderr** are streamed line-by-line back to the GUI through an `mpsc` channel.

---

## 📦 Installation

There are two ways to get Separatisme running: **install a pre-built binary** (fastest) or **build from source** (recommended if you want the latest code).

> ⚠️ **Important:** Separatisme is only a GUI front-end — it does **not** bundle the AI engine. You must install `audio-separator` separately (Step 1 below) regardless of which installation path you choose.

### Step 1 — Install `audio-separator` (required for all users)

`audio-separator` is a Python package that does the actual stem separation. Pick **one** of the options below depending on your hardware.

#### Option A — GPU (NVIDIA CUDA, fastest)

```bash
pip install "audio-separator[gpu]"
```

Requires:
- Python **3.9 – 3.12**
- An NVIDIA GPU with a recent driver
- CUDA-enabled PyTorch (usually pulled in automatically; verify with the command below)

#### Option B — CPU (works everywhere, slower)

```bash
pip install "audio-separator[cpu]"
```

No GPU required. Recommended for laptops, macOS without CUDA, or if GPU mode throws errors.

#### Verify the installation

```bash
audio-separator --version
```

You should see a version string (e.g. `0.28.1`). If the command is not found, see the [Troubleshooting](#-troubleshooting) section.

> 💡 **Using a virtual environment?** Activate it *before* launching Separatisme, otherwise the app won't see `audio-separator`. If you want to avoid this, install into the global Python environment.

#### Optional — confirm GPU is visible to PyTorch

```bash
python -c "import torch; print(torch.cuda.is_available())"
```

Prints `True` if CUDA is set up correctly, `False` otherwise (in which case use **CPU mode** in the app).

---

### Step 2 — Install Separatisme

Choose **one** of the options below.

#### Option A — Download a pre-built binary (easiest)

Grab the latest release for your OS from the [**Releases page**](https://github.com/<your-username>/Separatisme/releases):

| Platform | File |
|----------|------|
| Windows  | `Separatisme-vX.Y.Z-windows-x64.zip` |
| macOS (Apple Silicon) | `Separatisme-vX.Y.Z-macos-arm64.tar.gz` |
| macOS (Intel) | `Separatisme-vX.Y.Z-macos-x64.tar.gz` |
| Linux | `Separatisme-vX.Y.Z-linux-x86_64.tar.gz` |

1. Download and extract the archive.
2. Move the executable somewhere convenient:
   - **Windows:** move `Separatisme.exe` anywhere, optionally create a desktop shortcut.
   - **macOS:** move `Separatisme.app` to `/Applications`. On first launch, right-click → **Open** to bypass Gatekeeper.
   - **Linux:** move `Separatisme` to `~/.local/bin/` (or `/usr/local/bin/`) and `chmod +x Separatisme`.
3. Launch the app. You should see `Booting AI backend check...` → `Backend is stable (x.y.z). Ready.`

#### Option B — Build from source

**Prerequisites**

- [**Rust**](https://rustup.rs/) stable toolchain (≥ 1.75) — install with:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
  On Windows, also install the **Visual Studio Build Tools** (C++ workload) — the Rust installer will prompt you.

- **Linux only** — system libraries required by `eframe`:
  ```bash
  # Debian / Ubuntu
  sudo apt install build-essential pkg-config libgtk-3-dev libxcb-render0-dev \
      libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev

  # Fedora
  sudo dnf install gtk3-devel libxcb-devel libxkbcommon-devel openssl-devel

  # Arch
  sudo pacman -S base-devel gtk3 libxcb libxkbcommon openssl
  ```

**Build steps**

```bash
# 1. Clone the repo
git clone https://github.com/<your-username>/Separatisme.git
cd Separatisme

# 2. (Optional) Run in debug for development
cargo run

# 3. Build an optimized release binary
cargo build --release
```

The release binary lands at:

| Platform | Path |
|----------|------|
| Linux / macOS | `target/release/separatisme` |
| Windows       | `target\release\separatisme.exe` |

**Optional — install it system-wide**

```bash
# Linux / macOS
cargo install --path .
# or
cp target/release/separatisme ~/.local/bin/

# Windows (PowerShell)
Copy-Item target\release\separatisme.exe "$env:USERPROFILE\bin\"
```

Then run with `separatisme` from any terminal, or double-click the executable.

---

### ✅ Post-install smoke test

1. Launch Separatisme.
2. The log box should show something like:
   ```
   1. Booting AI backend check...
   2. Backend is stable (0.28.1). Ready.
   ```
3. If you see `⚠️ Could not find audio-separator in PATH`, jump to [Troubleshooting](#-troubleshooting).
4. Pick a short test clip (10–30 seconds), choose **htdemucs.yaml** + **CPU**, and hit **Separate Tracks** to confirm end-to-end functionality before processing full songs.

---

### 🧹 Uninstalling

| What | How |
|------|-----|
| Separatisme binary | Delete the executable / `.app` bundle. |
| `audio-separator` | `pip uninstall audio-separator` |
| Build artifacts | `cargo clean` in the repo folder. |

---

## 🎛️ Usage

1. **Launch** the app — you'll see `Booting AI backend check...` followed by the detected version of `audio-separator`.
2. **Input Audio** → click **Browse** and pick a `wav`, `mp3`, `flac`, or `m4a` file.
3. **Output Dir** → auto-filled to the input's folder; change it if you like.
4. **Model** → choose one from the dropdown (see table below).
5. **Hardware** → `GPU` or `CPU`.
6. **Separate Tracks** → sit back and watch the log stream. When it finishes, a *Done* dialog appears.

---

## 🎚️ Models

| # | Model (`--model_filename`) | Description |
|---|----------------------------|-------------|
| 0 | `UVR_MDXNET_KARA_2` | **Karaoke** — best for extracting vocals from a full mix. |
| 1 | `model_bs_roformer_ep_317_sdr_12.9755.ckpt` | **Best quality** — highest SDR, slower. |
| 2 | `htdemucs.yaml` | **Default** — 4-stem separation (vocals / drums / bass / other). Lighter. |
| 3 | `htdemucs_6s.yaml` | 6-stem separation (adds guitar + piano). **Heaviest.** |

> Demucs models benefit noticeably from CPU mode if you don't have CUDA configured correctly — pick **CPU (Safe Mode)** to avoid GPU errors.

---

## 🛠️ Troubleshooting

**`⚠️ Could not find audio-separator in PATH`**
Install it (`pip install audio-separator`) and ensure the pip script directory is on your `PATH`. On Windows this is typically `%USERPROFILE%\AppData\Local\Programs\Python\Python3x\Scripts`. On macOS/Linux, `~/.local/bin` or the `bin` folder of your virtualenv.

**GPU mode fails / CUDA errors**
Switch **Hardware** to `CPU (Safe Mode)`. Demucs in particular runs into CUDA issues on some setups.

**Separation is very slow**
Confirm GPU is selected and that `pip install "audio-separator[gpu]"` pulled a CUDA-enabled PyTorch. You can verify with:
```bash
python -c "import torch; print(torch.cuda.is_available())"
```

**App shows "Missing Info"**
Both an input file and an output directory must be set before processing can start.

**App launches but stays blank on macOS**
Try launching from Terminal to see the error:
```bash
/Applications/Separatisme.app/Contents/MacOS/Separatisme
```
Usually caused by a missing `audio-separator` in the environment the app inherits.

---

## 🗺️ Roadmap

- [ ] Resizable window and layout scaling
- [ ] Batch processing multiple files
- [ ] Save user preferences (last folder, last model)
- [ ] Direct download of newer models
- [ ] Custom `--output_format` (wav / mp3 / flac)

---

## 🤝 Contributing

Pull requests and issues are welcome! For larger changes, please open an issue first to discuss what you'd like to change.

1. Fork the repo
2. Create your feature branch (`git checkout -b feature/cool-thing`)
3. Commit your changes (`git commit -m 'Add cool thing'`)
4. Push (`git push origin feature/cool-thing`)
5. Open a Pull Request

---

## 📜 License

This project is licensed under the **MIT License** — see the [LICENSE](LICENSE) file for details.

---

## 🙏 Credits

- [**audio-separator**](https://github.com/karaokenerds/python-audio-separator) by Karaoke Nerds — the actual separation engine.
- [**UVR**](https://github.com/Anjok07/ultimatevocalremovergui) — source of the MDX / VR model families.
- [**Demucs**](https://github.com/facebookresearch/demucs) by Meta Research — the `htdemucs` / `htdemucs_6s` models.
- [**egui**](https://github.com/emilk/egui) & [**eframe**](https://github.com/emilk/egui/tree/master/crates/eframe) — the Rust GUI framework.
- [**rfd**](https://github.com/PolyMeilex/rfd) — native file dialogs.

---

<div align="center">
Made with 🦀 Rust and 🎶 music.
</div>
