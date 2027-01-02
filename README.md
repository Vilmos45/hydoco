# HyDoCo - Hyparland Dots Costumizer
You can costumize your hyprland presets, configs, with this lightweight terminal app.\
**Vilmos45:** ![Hackatime Badge](https://hackatime.hackclub.com/api/v1/badge/U0B9Z81761H/repo/Vilmos45/hydoco)\
This is a lightweight TUI (terminal user interface) Hyprland Dots Costumizer, written in rust. It is based on ratatui's templates, reads lua files via full-moon, and uses crossterm as backend.

## Dependencies:
Nothing yet, probably a working linux system.

## How to run:
Download the latest available release, and you are ready to go! You may want to give it sudo permisiion.
I'm trying to make hydoco work with every possible hyprland configuration, but there's no guarantee, that it will also work with yours.

## Features:
#### parameters:
Ex: `hydoco -- param1 param2 param3` or with cargo `cargo run -- param1 param2 param3`
- no-welcome: does not show a welcome popup
#### Pages:
###### Main page:
- some downloaded hyprlnad-related apps
- all of your lua files
- your backup files
- every other file in your /hypr folder
###### Keybinds page:
- your keybinds (key vombination, what does it do, from wich file, wich line)
- here you can edit them:
    - first select the keybind (Up-Down arrows/j-k)
    - press Enter to enter the editor
    - here you can rewrite your keybinds, and what they do, and their descriptions
    - to exit press enter again
    - when you're done, press Ctrl+ Shift + O to write out your changes in the appropriate files (remember to back-up before)

#### Shortcuts:
- Q, CTRL + C, ESC: exit
- TAB , right/left arrows (or clicking the tab name): to navigatebetween tabs
- Ctrl + S: create a backup
- Ctrl + Shift + O: writes out the modified settings, to the according files (be careful, always backup your files before modifying your config)

### Keybinds
see\
edit

### Appearance
Gaps\
Borders\
Border size\
Rounding\
Blur\
Shadows

### Animations
Enable\
Speed\
Preset

### Windows
Floating\
Tiling\
Focus\
Window rules

### Input
Keyboard\
Mouse\
Touchpad\
Gestures

### Laptop
...

### Waybar
Themes\
...

### Demo:
Not yet!

## To do:
backup

## How to build:
You need:
- a rust compiler (cargo)
- the crates from the .toml, or a network connection

Just run the `./build.sh` (cargo build) to build, the build will be generated in target/release. Then run: `cargo run` to run the project.

All the code lives in src/.

## AI disclosure:
I used AI for researches about hyprland's config files, rust crates, and when I couldn't move on, for debugging.