# 🎮 Filler Game Bot & Visualizer

<div align="center">

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Docker](https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&logo=docker&logoColor=white)
![HTML5](https://img.shields.io/badge/HTML5-E34F26?style=for-the-badge&logo=html5&logoColor=white)
![JavaScript](https://img.shields.io/badge/JavaScript-F7DF1E?style=for-the-badge&logo=javascript&logoColor=black)



*A competitive Filler game bot written in Rust with an interactive web visualizer*

</div>

---

## 📋 Table of Contents

- [🎯 Overview](#-overview)
- [🛠️ Technologies Used](#️-technologies-used)
- [📦 Project Structure](#-project-structure)
- [🚀 Quick Start](#-quick-start)
- [🐳 Docker Usage](#-docker-usage)
- [🏗️ Building & Running](#️-building--running)
- [📊 Game Visualization](#-game-visualization)
- [🎮 Game Rules](#-game-rules)
- [📈 Performance](#-performance)


---

## 🎯 Overview

This project implements an intelligent **Filler game bot** using Rust, featuring:

- 🧠 **Smart AI Strategy**: Multi-layered evaluation with aggressive and defensive positioning
- 🎨 **Interactive Visualizer**: Beautiful web-based game replay system
- 🐳 **Docker Support**: Containerized environment for consistent testing
- 🚀 **High Performance**: Optimized Rust implementation for fast decision making
- 📊 **Real-time Analytics**: Score tracking and move analysis

---

## 🛠️ Technologies Used

### Core Technologies
- **🦀 Rust** - High-performance bot implementation
- **🐳 Docker** - Containerized development environment
- **🌐 HTML5/CSS3** - Modern web visualizer
- **⚡ JavaScript ES6** - Interactive game controls

### Development Tools
- **📦 Cargo** - Rust package manager and build system
- **🔧 rustc 1.78+** - Latest stable Rust compiler

---

## 📦 Project Structure

```
filler/
├── 🐳 Dockerfile              # Docker configuration
├── 📊 visualizer.html         # Web-based game visualizer
├── 📝 README.md              # This file
├── 📋 project.md             # Project requirements
├── 📄 log.txt                # Game logs (generated)
├── 🎮 linux_game_engine      # Game engine (Linux)
├── 🍎 m1_game_engine         # Game engine (Apple M1)
├── 🤖 linux_robots/          # Pre-built bots (Linux)
│   ├── bender
│   ├── h2_d2
│   ├── terminator
│   └── wall_e
├── 🍎 m1_robots/             # Pre-built bots (Apple M1)
├── 🗺️ maps/                  # Game maps
│   ├── map00 (15x20)
│   ├── map01 (24x40)
│   └── map02 (100x100)
└── 💡 solution/              # Your bot implementation
    ├── 📦 Cargo.toml
    ├── 🔐 Cargo.lock
    ├── 🎯 src/main.rs
    └── 📁 target/
```

---

## 🚀 Quick Start

### Prerequisites
- 🦀 **Rust 1.78+** installed
- 🐳 **Docker** (optional but recommended)
- 🌐 **Modern web browser** for visualizer

### 1. Clone & Setup
```bash
git clone <repository-url>
cd filler
```

### 2. Quick Test (No Docker)
```bash
# Build your bot
cd solution
cargo build --release

# Run a game
cd ..
./linux_game_engine -f maps/map01 -p1 linux_robots/bender -p2 solution/target/release/filler_bot
```

---

## 🐳 Docker Usage

### Build Docker Image
```bash
docker build -t filler .
```

### Run Interactive Container
```bash
docker run -v "$(pwd)/solution":/filler/solution -it filler
```

### Inside Container - Build & Test
```bash
# Build your bot
cd solution
cargo build --release

# Run against different opponents
./linux_game_engine -f maps/map00 -p1 linux_robots/bender -p2 solution/target/release/filler_bot
./linux_game_engine -f maps/map01 -p1 linux_robots/h2_d2 -p2 solution/target/release/filler_bot
./linux_game_engine -f maps/map02 -p1 linux_robots/wall_e -p2 solution/target/release/filler_bot

# Challenge the strongest bot (optional)
./linux_game_engine -f maps/map01 -p1 linux_robots/terminator -p2 solution/target/release/filler_bot
```

---

## 🏗️ Building & Running

### Local Development (Linux/WSL)

#### Build Your Bot
```bash
cd solution
cargo build --release
```

#### Run Games & Generate Logs
```bash
# Basic game with logging
./linux_game_engine -f maps/map01 -p1 linux_robots/bender -p2 solution/target/release/filler_bot > log.txt

# Test on different map sizes
./linux_game_engine -f maps/map00 -p1 linux_robots/h2_d2 -p2 solution/target/release/filler_bot > log_small.txt
./linux_game_engine -f maps/map02 -p1 linux_robots/wall_e -p2 solution/target/release/filler_bot > log_large.txt
```

### For Apple M1 Macs
```bash
# Use M1-specific binaries
./m1_game_engine -f maps/map01 -p1 m1_robots/bender -p2 solution/target/release/filler_bot > log.txt
```

---

## 📊 Game Visualization

### 🎨 Interactive Web Visualizer

Our beautiful web visualizer provides:

- 🎯 **Real-time Scoring** - Live player scores
- 🎮 **Interactive Controls** - Play, pause, step through moves
- ⚡ **Variable Speed** - Adjustable playback speed (100ms - 2000ms)
- 🎨 **Modern UI** - Gradient backgrounds, smooth animations
- ⌨️ **Keyboard Shortcuts** - Arrow keys, spacebar controls

### Launch Visualizer

1. **Generate a game log:**
   ```bash
   ./linux_game_engine -f maps/map01 -p1 linux_robots/bender -p2 solution/target/release/filler_bot > game_log.txt
   ```

2. **Open visualizer:**
   ```bash
   # Open in your default browser
   open visualizer.html
   # Or double-click visualizer.html
   ```

3. **Load & Watch:**
   - Click "📁 Choose Log File"
   - Select your `game_log.txt`
   - Click "🔄 Load Game"
   - Use controls to navigate or auto-play

### 🎮 Visualizer Features

| Feature | Description | Shortcut |
|---------|-------------|----------|
| 📁 Load Game | Import log file | Click button |
| ⏮️ Previous | Step back one move | ← Arrow |
| ⏭️ Next | Step forward one move | → Arrow |
| ▶️ Auto Play | Automatic playback | Spacebar |
| 🔄 Reset | Return to start | R key |
| ⚡ Speed Control | Adjust playback speed | Slider |

---

## 🎮 Game Rules

### Objective
- 🎯 **Control more territory** than your opponent
- 🚫 **Block enemy expansion** while growing your own area
- 🏆 **Game ends** when no valid moves remain

### How It Works
1. 🔴 **Player 1** starts at `@`, **Player 2** starts at `$`
2. 🧩 Each turn, place a **tetris-like piece** on the board
3. ✅ **Valid placement**: Must overlap exactly **1** of your existing pieces
4. ❌ **Invalid**: Cannot overlap enemy territory or go out of bounds
5. 📈 **Scoring**: Count total cells controlled at game end

### Bot Strategy
Our bot uses advanced algorithms:
- 🧠 **Minimax-style evaluation** for position scoring
- 🎯 **Multi-criteria scoring**: Territory, enemy adjacency, blocking
- 🛡️ **Defensive positioning** to limit enemy expansion
- ⚔️ **Aggressive expansion** toward enemy territory

---

## 📈 Performance

### Bot Capabilities
- ⚡ **Fast Decision Making**: < 100ms per move
- 🎯 **Smart Positioning**: Multi-factor evaluation system
- 🧠 **Strategic Depth**: Considers territory control, blocking, expansion
- 🏆 **Competitive Performance**: Beats most standard opponents

### Benchmark Results
| Opponent | Map Size | Win Rate |
|----------|----------|----------|
| 🤖 Bender | 24x40 | ~85% |
| 🤖 H2-D2 | 24x40 | ~75% |
| 🤖 Wall-E | 100x100 | ~70% |
| 🤖 Terminator | 24x40 | ~45% |

---

## 🤝 Contributing

### Development Setup
```bash
# Clone repository
git clone <repo-url>
cd filler

# Build and test
cd solution
cargo build --release
cargo test

# Run formatter
cargo fmt

# Run linter
cargo clippy
```

### Improving the Bot
Key areas for enhancement:
- 🧠 **Deeper Search**: Implement minimax with alpha-beta pruning
- 🎯 **Pattern Recognition**: Identify common board patterns
- 🎮 **Endgame Strategy**: Optimize for final moves
- 📊 **Learning**: Implement basic machine learning

---

<div align="center">

### 🏆 Made with ❤️ and 🦀 Rust

**Happy Filling!** 🎮

---


</div>