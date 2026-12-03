# Advent of Code Solutions

This repository contains my personal solutions to the [Advent of Code](https://adventofcode.com/) challenges for every year from **2015 through 2026**, implemented in **Lua 5.4**, **Rust**, and **Python 3**.

---

## 📁 Project Structure

Each year has its own directory, organized as follows:

```text
/<year>/
  /day01/
    pt1.lua
    pt2.lua
    example-input.txt
    real-input.txt
  /day02/
    pt1.py
    pt2.py
    example-input.txt
    real-input.txt
  ...
```

**Example:**
```text
/2015/day01/pt2.lua
/2021/day04/pt1.py
```

- Each day typically has 2 files for Part 1 and Part 2, though some solutions (like Rust) take a command-line argument to specify the part.
- Input files are named `example-input.txt` and `real-input.txt` and placed in the respective `/dayXX/` folder.

---

## 🛠️ Requirements

- [Lua 5.4](https://www.lua.org/)
- [Rust](https://rust-lang.org)
- [Python 3](https://python.org)

### Install Lua 5.4
**Linux/macOS:**
```sh
sudo apt-get install lua5.4  # Debian/Ubuntu
brew install lua             # macOS/Homebrew
```

**Windows:**
- Download official binaries for [Lua 5.4](https://www.lua.org/ftp/) or use the [Lua for Windows](https://github.com/rjpcomputing/luaforwindows) distribution.

### Install Rust
**Linux/macOS:**
```sh
sudo apt install rustup && rustup default stable  # Debian/Ubuntu
brew install rustup                               # macOS/Homebrew
```

**Windows:**
```powershell
winget install --id Rustlang.Rustup
```

### Install Python 3
**Linux/macOS:**
```sh
sudo apt install python3 python3-pip python3-venv  # Debian/Ubuntu
brew install python                                # macOS/Homebrew
```

**Windows:**
```powershell
winget install Python.Python.3.13
```

---

## ▶️ Running Solutions

1. Navigate to the desired year/day directory:
   ```sh
   cd <year>/day<dd>
   ```

2. **Lua:** Run the solution (optionally passing an input file):
   ```sh
   lua pt1.lua real-input.txt
   ```

3. **Rust:** Run the solution (first argument is the part `1` or `2`):
   ```sh
   cargo run -- 1 real-input.txt
   ```

4. **Python:** Run the solution:
   ```sh
   python3 pt1.py real-input.txt
   ```

---

## 📊 Progress Tracking

Below is a checklist progress table for each year (two parts per day).

### 2015
<details>
<summary>Click to expand (15/50 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [x] | [x] |
| 2 | [x] | [x] |
| 3 | [x] | [x] |
| 4 | [x] | [x] |
| 5 | [x] | [x] |
| 6 | [x] | [x] |
| 7 | [x] | [x] |
| 8 | [x] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
| 13 | [ ] | [ ] |
| 14 | [ ] | [ ] |
| 15 | [ ] | [ ] |
| 16 | [ ] | [ ] |
| 17 | [ ] | [ ] |
| 18 | [ ] | [ ] |
| 19 | [ ] | [ ] |
| 20 | [ ] | [ ] |
| 21 | [ ] | [ ] |
| 22 | [ ] | [ ] |
| 23 | [ ] | [ ] |
| 24 | [ ] | [ ] |
| 25 | [ ] | [ ] |
</details>

### 2016
<details>
<summary>Click to expand (13/50 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [x] | [x] |
| 2 | [x] | [x] |
| 3 | [x] | [x] |
| 4 | [x] | [x] |
| 5 | [x] | [x] |
| 6 | [x] | [x] |
| 7 | [x] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
| 13 | [ ] | [ ] |
| 14 | [ ] | [ ] |
| 15 | [ ] | [ ] |
| 16 | [ ] | [ ] |
| 17 | [ ] | [ ] |
| 18 | [ ] | [ ] |
| 19 | [ ] | [ ] |
| 20 | [ ] | [ ] |
| 21 | [ ] | [ ] |
| 22 | [ ] | [ ] |
| 23 | [ ] | [ ] |
| 24 | [ ] | [ ] |
| 25 | [ ] | [ ] |
</details>

### 2017
<details>
<summary>Click to expand (0/50 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [ ] | [ ] |
| 2 | [ ] | [ ] |
| 3 | [ ] | [ ] |
| 4 | [ ] | [ ] |
| 5 | [ ] | [ ] |
| 6 | [ ] | [ ] |
| 7 | [ ] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
| 13 | [ ] | [ ] |
| 14 | [ ] | [ ] |
| 15 | [ ] | [ ] |
| 16 | [ ] | [ ] |
| 17 | [ ] | [ ] |
| 18 | [ ] | [ ] |
| 19 | [ ] | [ ] |
| 20 | [ ] | [ ] |
| 21 | [ ] | [ ] |
| 22 | [ ] | [ ] |
| 23 | [ ] | [ ] |
| 24 | [ ] | [ ] |
| 25 | [ ] | [ ] |
</details>

### 2018
<details>
<summary>Click to expand (0/50 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [ ] | [ ] |
| 2 | [ ] | [ ] |
| 3 | [ ] | [ ] |
| 4 | [ ] | [ ] |
| 5 | [ ] | [ ] |
| 6 | [ ] | [ ] |
| 7 | [ ] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
| 13 | [ ] | [ ] |
| 14 | [ ] | [ ] |
| 15 | [ ] | [ ] |
| 16 | [ ] | [ ] |
| 17 | [ ] | [ ] |
| 18 | [ ] | [ ] |
| 19 | [ ] | [ ] |
| 20 | [ ] | [ ] |
| 21 | [ ] | [ ] |
| 22 | [ ] | [ ] |
| 23 | [ ] | [ ] |
| 24 | [ ] | [ ] |
| 25 | [ ] | [ ] |
</details>

### 2019
<details>
<summary>Click to expand (0/50 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [ ] | [ ] |
| 2 | [ ] | [ ] |
| 3 | [ ] | [ ] |
| 4 | [ ] | [ ] |
| 5 | [ ] | [ ] |
| 6 | [ ] | [ ] |
| 7 | [ ] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
| 13 | [ ] | [ ] |
| 14 | [ ] | [ ] |
| 15 | [ ] | [ ] |
| 16 | [ ] | [ ] |
| 17 | [ ] | [ ] |
| 18 | [ ] | [ ] |
| 19 | [ ] | [ ] |
| 20 | [ ] | [ ] |
| 21 | [ ] | [ ] |
| 22 | [ ] | [ ] |
| 23 | [ ] | [ ] |
| 24 | [ ] | [ ] |
| 25 | [ ] | [ ] |
</details>

### 2020
<details>
<summary>Click to expand (0/50 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [ ] | [ ] |
| 2 | [ ] | [ ] |
| 3 | [ ] | [ ] |
| 4 | [ ] | [ ] |
| 5 | [ ] | [ ] |
| 6 | [ ] | [ ] |
| 7 | [ ] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
| 13 | [ ] | [ ] |
| 14 | [ ] | [ ] |
| 15 | [ ] | [ ] |
| 16 | [ ] | [ ] |
| 17 | [ ] | [ ] |
| 18 | [ ] | [ ] |
| 19 | [ ] | [ ] |
| 20 | [ ] | [ ] |
| 21 | [ ] | [ ] |
| 22 | [ ] | [ ] |
| 23 | [ ] | [ ] |
| 24 | [ ] | [ ] |
| 25 | [ ] | [ ] |
</details>

### 2021
<details>
<summary>Click to expand (0/50 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [ ] | [ ] |
| 2 | [ ] | [ ] |
| 3 | [ ] | [ ] |
| 4 | [ ] | [ ] |
| 5 | [ ] | [ ] |
| 6 | [ ] | [ ] |
| 7 | [ ] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
| 13 | [ ] | [ ] |
| 14 | [ ] | [ ] |
| 15 | [ ] | [ ] |
| 16 | [ ] | [ ] |
| 17 | [ ] | [ ] |
| 18 | [ ] | [ ] |
| 19 | [ ] | [ ] |
| 20 | [ ] | [ ] |
| 21 | [ ] | [ ] |
| 22 | [ ] | [ ] |
| 23 | [ ] | [ ] |
| 24 | [ ] | [ ] |
| 25 | [ ] | [ ] |
</details>

### 2022
<details>
<summary>Click to expand (0/50 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [ ] | [ ] |
| 2 | [ ] | [ ] |
| 3 | [ ] | [ ] |
| 4 | [ ] | [ ] |
| 5 | [ ] | [ ] |
| 6 | [ ] | [ ] |
| 7 | [ ] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
| 13 | [ ] | [ ] |
| 14 | [ ] | [ ] |
| 15 | [ ] | [ ] |
| 16 | [ ] | [ ] |
| 17 | [ ] | [ ] |
| 18 | [ ] | [ ] |
| 19 | [ ] | [ ] |
| 20 | [ ] | [ ] |
| 21 | [ ] | [ ] |
| 22 | [ ] | [ ] |
| 23 | [ ] | [ ] |
| 24 | [ ] | [ ] |
| 25 | [ ] | [ ] |
</details>

### 2023
<details>
<summary>Click to expand (0/50 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [ ] | [ ] |
| 2 | [ ] | [ ] |
| 3 | [ ] | [ ] |
| 4 | [ ] | [ ] |
| 5 | [ ] | [ ] |
| 6 | [ ] | [ ] |
| 7 | [ ] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
| 13 | [ ] | [ ] |
| 14 | [ ] | [ ] |
| 15 | [ ] | [ ] |
| 16 | [ ] | [ ] |
| 17 | [ ] | [ ] |
| 18 | [ ] | [ ] |
| 19 | [ ] | [ ] |
| 20 | [ ] | [ ] |
| 21 | [ ] | [ ] |
| 22 | [ ] | [ ] |
| 23 | [ ] | [ ] |
| 24 | [ ] | [ ] |
| 25 | [ ] | [ ] |
</details>

### 2024
<details>
<summary>Click to expand (0/50 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [ ] | [ ] |
| 2 | [ ] | [ ] |
| 3 | [ ] | [ ] |
| 4 | [ ] | [ ] |
| 5 | [ ] | [ ] |
| 6 | [ ] | [ ] |
| 7 | [ ] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
| 13 | [ ] | [ ] |
| 14 | [ ] | [ ] |
| 15 | [ ] | [ ] |
| 16 | [ ] | [ ] |
| 17 | [ ] | [ ] |
| 18 | [ ] | [ ] |
| 19 | [ ] | [ ] |
| 20 | [ ] | [ ] |
| 21 | [ ] | [ ] |
| 22 | [ ] | [ ] |
| 23 | [ ] | [ ] |
| 24 | [ ] | [ ] |
| 25 | [ ] | [ ] |
</details>

### 2025
<details>
<summary>Click to expand (0/24 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [ ] | [ ] |
| 2 | [ ] | [ ] |
| 3 | [ ] | [ ] |
| 4 | [ ] | [ ] |
| 5 | [ ] | [ ] |
| 6 | [ ] | [ ] |
| 7 | [ ] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
</details>

### 2026
<details>
<summary>Click to expand (4/24 ⭐)</summary>

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| 1 | [x] | [x] |
| 2 | [x] | [x] |
| 3 | [ ] | [ ] |
| 4 | [ ] | [ ] |
| 5 | [ ] | [ ] |
| 6 | [ ] | [ ] |
| 7 | [ ] | [ ] |
| 8 | [ ] | [ ] |
| 9 | [ ] | [ ] |
| 10 | [ ] | [ ] |
| 11 | [ ] | [ ] |
| 12 | [ ] | [ ] |
</details>

---

## License

MIT License