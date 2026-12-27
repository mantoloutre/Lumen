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
    - make all lines the SAME length (except for the 4 header lines).
    - don't surround the map in walls, the reader already does that alone

exemple of what NOT to do:

````
1111
1051
1401
1111
````

or

````
040
50
````

exemple of what TO DO:

````
04
50
````

> the map can be as big as you want
> however you need one player spawn (4 )
> and at least 1 enemy spawn (5 )
> exemple: of a complete file

````
Crawler:0
Lurker:2
Moth:0
LightThief:0
00000000000000000000
00000000040000000000
00001111111111110000
00000000000000000000
00000000000000000000
00000000000000000000
00000000000100050000
00000000000100000000
00000000000100000000
00000000000100000000
00000000050100000000
00000000000100000000
00000000000100000000
00000000000100000000
00001111111100000000
00000000000000000000
````

#### Some info for the map

- empty lines are skipped (same for lines with only space )
  (line.trim.is_empty() )
- enemy counts and enemy spawns are not linked
  in any way. so you can have 20 enemies and 2 spawn
  or also 20 spawns and two enemies.
- in the map, unknown numbers/chars will transform
  in a wall