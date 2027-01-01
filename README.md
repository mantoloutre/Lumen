# Lumen

It's a small 3d game written in rust
with [macroquad](http://macroquad.rs), built around one idea: **light is everything**. Your lamp is
your health, lumens are your currency and the only one thing that's out there trying to get you is
darkness :3.

## Little view of in game

![Screenshot](screenshots/what_the_game_looks_like_right_now.png)

## Controls

- wasd / arrow key moving
- mouse aiming (only 3d view )
- `tab` button (switch from 3d view to minimap view)
- left-click: shoot (only in 3d view )
- `l` / `b` / `n` : reset/previous/next level (if the level doesn't exist
  you just get the old map)
- `m`: main menu/ start game
- `u` (will be removed at some point): kill all enemies
- `p`: pause game (doesn't reset level )
- `9`: (in game) add 999 to carried_lumens

## The idea behind it

As everyone would say, i wanted something pretty unique, so I came up with this.

Most games treat light as simply rendering, well, I’ve taken this a bit farther. In the game, light
is
the game.
Lanterns drain, darkness likes that cuz it want to get to you. Wether that end up fun is exactly
what me building it is supposed to find out :D!

## How to play

## Window

It was not tested on a virtual machine, so I cannot guarantee it works on a virtual machine.

1. download the latest released .zip folder
2. extract the .exe
3. run the .exe
4. accept that I did not pay to sign the .exe so it’s not verified and the author is unknown even if
   I'm the author
5. enjoy the game!!!

## Linux

1. make sure you have the right library (usually those are already there )
    - libX11 and libXi (X11 windowing and XInput; works on Wayland via XWayland)
    - libGL (Mesa or proprietary GPU OpenGL drivers)
    - libasound (ALSA audio)
2. download the latest released .tar.gz folder
3. extract the executable file inside
4. run the executable file
5. enjoy!!!

---

todo:

- how to build from source