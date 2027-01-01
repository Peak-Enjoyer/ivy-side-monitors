IVY SIDE MONITORS
=================

Version 4.2.0

New in 4.2: with the preset Sound Mountains the side monitors can carry on the
colors of the main screen and move with your music. Side monitors that are
switched off for a preset stay off after a restart.

New in 4.1: IVY Touch, your Android phone in a window on the PC, over Wi-Fi.
It uses scrcpy, which it gets from its makers on your click.

New in 4.0: a new window with 34 themes, zoom, search, and parts you can pull
to the size you like.

New in 3.6: IVY Gear, software for the Inphic IN9 mouse.

New in 3.5: IVY Halo, the LED strip in the room, from the PC (Bluetooth).

New in 3.3: Alt+W is remembered with each sync preset.

The whole IVY Toolbox is included, so this version also has IVY Glow (the
RGB lights inside the PC) and the Sync Presets tab.


WHAT IT IS
----------

Screen ambience: the monitors next to the main one glow in its colors, so
a game seems to go on past the edge of the screen. It can start by itself
when something is full screen on the main monitor.

Side Monitors is a part of IVY Toolbox. The apps are one program with one
home screen. This project has the whole program, so it can be built and
installed on its own.


WHAT YOU NEED FIRST
-------------------

  - Windows 11 (that is what it was made and tested on)
  - two or more monitors


HOW TO INSTALL
--------------

  1. On GitHub, open this project, click "Releases" on the right and
     download the .zip file of the newest version.
  2. Unzip it into a folder where it can stay, for example
     Documents\IVY Toolbox. Keep all the files together.
  3. Open "IVY Toolbox.exe". Windows may warn about an unknown program,
     because it is home-made and not signed.
  4. Pick Side Monitors on the home screen.

Your settings are kept in the folder app\data (in the zip: data), next to
the program.


HOW TO USE IT
-------------

  Alt+W switches it on and off (you can change the key).
  Alt+X does the same on the main monitor; double-click the glow to close it.
  Choose whether it is off, always on, or only on while something is full
  screen. You can also set brightness, vividness, smoothness and how far
  the glow spreads, and leave a monitor out.


UPDATE
------

Close the program (right-click its icon next to the clock, then quit).
Copy the new files over the old ones, but keep your "data" folder.


REMOVE
------

Switch off "start with Windows" in the program, close it and delete its
folder. If you let it read the CPU temperature, press "Stop reading the
temperature" in the program first: that removes the helper.


WHAT IS IN THIS PROJECT
-----------------------

  The files that belong to Side Monitors itself:
    src\side.rs      the glow on the other monitors
    src\capture.rs   reads the colors of the main monitor
  The rest is shared by all the apps. TECHNICAL.md has the details.

  To build it yourself: install Rust (https://rustup.rs), then run
      cargo build --release --bin ivy_light --bin ivy_heat --bin ivy_ram
  and copy target\release\ivy_light.exe to app\IVY Toolbox.exe and
  target\release\ivy_heat.exe to app\IVY Light Temperature.exe and
  target\release\ivy_ram.exe to app\IVY Glow Memory.exe.
