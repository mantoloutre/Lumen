[MENU](../README.md)

# Map creation

whatever the map size you put, the function reading it
will always make a wall all around the map, so just do the inside

- 0 = tiles
- 1 = walls
- 4 = player spawn (mandatory, min 1, max 1)
- 5 = enemy spawn (mandatory, min 1)

#### Fallback map

If you always go to the next level, but the map is going to the
default map, it means that the files doesn't exist.

The reason i don't put a hard limit is that i want to let
the players (possibly you) create level and put them in the assets/
folder :D!

### levels :

1. classic
2. big map
3. annoying map
4. BIG map

# how to make a map file

1. name the file "level" and then any number for the level so like: <br>
   level6.txt
2. for the first 4 lines, you will make the number of enemies. here exemple: <br>

Crawler:2<br>
LightThief:1<br>
Moth:2<br>
Lurker:1<br>

> They can be of any order, as long as all 4 are there.<br>
> You can also go see level i already made to know

also do not put empty lines preferably...

3. for the map, some rules (or else i won't be happy and my game won't like you) <br>
    - make all lines the SAME length.
    - don't surround the map in walls, the reader already does that alone

exemple of what NOT to do:<br>
1111<br>
1051<br>
1401<br>
1111<br>
or<br>
040<br>
50<br>
exemple of what TO DO:<br>
04<br>
50<br>
> the map can be as big as you want<br>
> however you need one player spawn (4 )
> and at least 1 enemy spawn (5 )<br>
> exemple: of a complete file <br>
> Crawler:0<br>
> Lurker:2<br>
> Moth:0<br>
> LightThief:0<br>
> 00000000000000000000<br>
> 00000000040000000000<br>
> 00001111111111110000<br>
> 00000000000000000000<br>
> 00000000000000000000<br>
> 00000000000000000000<br>
> 00000000000100050000<br>
> 00000000000100000000<br>
> 00000000000100000000<br>
> 00000000000100000000<br>
> 00000000050100000000<br>
> 00000000000100000000<br>
> 00000000000100000000<br>
> 00000000000100000000<br>
> 00001111111100000000<br>
> 00000000000000000000<br>