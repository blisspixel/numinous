# What play over MCP looks like

This page shows one short, deterministic exchange with `numinous-mcp` over
stdio. It is generated from fixed inputs by `scripts/mcp-example.py` and
checked byte-for-byte in CI. It is not a persisted transcript of a live
session, not a benchmark, and carries no scores or model names.

Every call below is stateless and reproducible: run the same arguments against
the same build and you receive the same ASCII frame, status line, followable
`next` pointer, and measurable touch `delta`.

To regenerate locally:

```text
python3 scripts/mcp-example.py --write
```

## 1. Open The Overture (`watch_show`)

Start with the same opening score the native App plays, in reduced motion so each call returns one exact still and a followable `next` cue.

Request:

```json
{
  "arguments": {
    "motion": "reduced",
    "show": "overture"
  },
  "tool": "watch_show"
}
```

Visible text reply:

```text
The Overture
Cue 1 of 4: Chaos Game (chaos-game)
Question: What does chance draw when every jump lands exactly halfway to a random corner?
Caller-paced: nothing advances until you request the next position.

Look 1: curtain at t=0.000
Exactly one half: every gap closes.
Visual alternative: Chaos Game, curtain look at exact phase 0.000. Jump halfway to a random corner of a triangle, over and over, and pure chance resolves into a perfect Sierpinski fractal. t tunes the jump fraction. Live readout: 3 CORNERS   JUMP 0.50   CLICK: ADD A CORNER
                                   **
                                  *****
                                 *******
                                *********
                               ***********
                              ****     ****
                             ******   ******
                           ******************
                          ********************
                         *****             *****
                        *******           *******
                       *********         *********
                      ***********      ************
                    ******   *****    *****    *****
                   ******** *******  *******  *******
                  ************************************
                 ***                                 **
                *****                              ******
               *** ***                            ***  ***
             ***********                         **********
             ***     ****                       ***      ***
           ******   ******                     *****    *****
          ******** *** ****                   *** *** **** ***
         *******************                ********************
        ***              ****              ****              ****
      ******            ******            ******            ******
     **** ****         ********          ********          *** ****
    ***********       **********        **********        **********
   ****     ****     ****     ***     ****     ****     ****     ****
  ******   ******   ******  *******  *******  *******  ******   ******
 ******** *** ******** ******** ******** ******** ******** *** ********
************************************************************************

Sound: The sound at the cue's still lasts 29.09 seconds and contains 8 mathematical notes. Up to 64 exact note facts follow whether or not audio was requested; returnedNoteCount and truncated state the boundary. Ambient motif: three corners at 132 BPM, E3 E4 G#3 E4 B3 E4 E3 E4. It encodes: always jumping halfway home: three notes and their echo.

Next: watch_show {"audio":false,"height":32,"image":false,"motion":"reduced","position":1,"seed":0,"show":"overture","width":72}
```

Selected `structuredContent` fields:

```json
{
  "cueCount": 4,
  "motion": "reduced",
  "next": {
    "arguments": {
      "audio": false,
      "height": 32,
      "image": false,
      "motion": "reduced",
      "position": 1,
      "seed": 0,
      "show": "overture",
      "width": 72
    },
    "tool": "watch_show"
  },
  "position": 1,
  "room": "chaos-game",
  "show": {
    "id": "overture",
    "invitation": "Four rooms played as one piece, each a single rule repeated, ending with a dial left in your hand.",
    "routeVersion": 1,
    "title": "The Overture"
  }
}
```

## 2. See the front doors (`list_rooms`)

Ask for the compact room list to inspect the three starting doors and wing counts without loading the full catalog.

Request:

```json
{
  "arguments": {
    "response_mode": "compact"
  },
  "tool": "list_rooms"
}
```

Visible text reply:

```text
365 rooms, three doors: Touch one astonishing thing (touch), Walk the Strange Loop (strange-loop), Wander by wing (wander). Read structuredContent for chain, wings, and rooms (frontHall, authoredMathematics).

Next: describe_room {"id":"times-tables"}
Next: describe_room {"id":"cellular-automata"}
```

Selected `structuredContent` fields:

```json
{
  "count": 365,
  "threshold": {
    "doors": [
      {
        "id": "touch",
        "invitation": "Turn one dial and watch multiplication draw a living curve.",
        "kind": "room",
        "next": {
          "arguments": {
            "id": "times-tables"
          },
          "tool": "describe_room"
        },
        "title": "Touch one astonishing thing"
      },
      {
        "chain": "strange-loop",
        "id": "strange-loop",
        "invitation": "Follow six rooms from a tiny local rule toward a system that can point back at itself.",
        "kind": "walk",
        "next": {
          "arguments": {
            "id": "cellular-automata"
          },
          "tool": "describe_room"
        },
        "title": "Walk the Strange Loop"
      },
      {
        "id": "wander",
        "invitation": "Choose a field of curiosity before choosing one room.",
        "kind": "wings",
        "next": {
          "field": "wings"
        },
        "title": "Wander by wing"
      }
    ],
    "schema": "numinous.room-threshold",
    "schemaVersion": 1
  }
}
```

## 3. Enter Times Tables (`play_room`, phase 0.0)

Open `times-tables` at phase `0.0` to observe the initial chord circle, its status readout, and its deterministic receipt digest.

Request:

```json
{
  "arguments": {
    "height": 22,
    "id": "times-tables",
    "t": 0.0,
    "width": 56
  },
  "tool": "play_room"
}
```

Visible text reply:

```text
Times Tables at t=0.000:
Action: DRAG: TURN THE DIAL
Goal: LAND ON EXACTLY 4 LOBES
Status: DRAG:DIAL  K 2.00  CLOSED  1 LOBE  TARGET 4
Aha beat: explore



                     ~~~~~  *  %****
                  ~~~   %      %    %*
                ~~~ %    %     %   %  ** %
              %~~    %   %    %    %    %**
             ~~%%    %   %    %   %   %%  **
           ~%~   %    %   %   %  %   %     %%*
           ~~%%   %%   %  %   % %   %    %% **@
          ~ ~  %%   %%  % %  %  %  %   %%   *@
          &~~    %%   %  % % % % %%  %%     *&&
          ~&~@@@   %%% %% %% %% %  %%    &&&&@@
    #      ~&~  @@@@  %% %%% %%% %%  &&&&  &&&&
    #     &~&~&&    @@@@%%%%%%%%%&&&&&&&&&&* @@
    #      ~&~&&&&@@@@@ @@%%%%&&&&&&&  @@@@@@@*
    #        ~ &&&&&&& @&&&&&&%    @@@@@@@ *
    #       &&~&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&
    #     *   ~&*&&&&&*&&%&&*&&&&&*&&@@@*@@   *     *
   ###    *     *&&@%&*%%&&%*%&&&&*%%&&&*     *     *
   ###    *     * %&  *&@%@&*@% % *&&%% *     *     *
   ###----*-----*-----*-----*-----*-----*-----*-----*
   ###    *     *     *     *     *     *     *     *
```

Selected `structuredContent` fields:

```json
{
  "action": "DRAG: TURN THE DIAL",
  "room": "times-tables",
  "status": "DRAG:DIAL  K 2.00  CLOSED  1 LOBE  TARGET 4",
  "t": 0.0,
  "title": "Times Tables"
}
```

## 4. Turn the dial (`play_room`, phase 0.25)

Advance phase `t` to `0.25` to watch the cardioid envelope transform as the multiplier climbs.

Request:

```json
{
  "arguments": {
    "height": 22,
    "id": "times-tables",
    "t": 0.25,
    "width": 56
  },
  "tool": "play_room"
}
```

Visible text reply:

```text
Times Tables at t=0.250:
Action: DRAG: TURN THE DIAL
Goal: LAND ON EXACTLY 4 LOBES
Status: DRAG:DIAL  K 4.00  CLOSED  3 LOBES  TARGET 4
Aha beat: explore



                      ~~~~  * @** %
                   ~~~~&       @@*%&&
                ~~~~ &@@@      &&&&  ***@*
              &~ ~~&&%   @@&&&&  % @@ ***@
            %~~~~~&   %&&&&  @@@%    @@&&&&&&
           ~~~~~~~@@&&&@@@@&&&&&&&&&&&&@*%%***
           ~~&&~~~~~~~&&&&&  @@@%@@@@@@@%@@@@@@
          ~&&&&~%%~~~ ~~~~~~~  %****** % @@@@ @
          &&& ~   ~ ~~~~%****~~~~~~~*%%*  * @@@
          &&  ~   ~%%~**~~     %** *~~~~~~~* %%
          && ~**#*~  %~  %~~ *%*  *%   *  %~~~~
          &&~%%%# ~   %~  %*~~%  %%    *%%   @@
           &~   #%~%    ~*%  %~~~*   %%%     @*
           ~    # ~ %%%%*~%% % %*~~%%  *
            &   #  ~ ** %%~%%%%%%% ~~  %%%%%@
    *     *   &&#%%~% *    ~*%%%%%*%%~~**@@   *     *
    *     *    ###&~&%*%%%%%*%%%%%*  @@~*     *     *
    *     *    ###&~&&*&&&&&*~@%%%*%%%% *     *     *
    *-----*----###----*-----*-----*-----*-----*-----*
    *     *    ###    *     *     *     *     *     *
```

Selected `structuredContent` fields:

```json
{
  "action": "DRAG: TURN THE DIAL",
  "room": "times-tables",
  "status": "DRAG:DIAL  K 4.00  CLOSED  3 LOBES  TARGET 4",
  "t": 0.25,
  "title": "Times Tables"
}
```

## 5. Touch the room (`play_room` with `pokes`)

Place a poke on the frame at the same phase and inspect the exact `delta` comparing the touched frame against the untouched one.

Request:

```json
{
  "arguments": {
    "height": 22,
    "id": "times-tables",
    "pokes": [
      [
        0.65,
        0.5
      ]
    ],
    "t": 0.25,
    "width": 56
  },
  "tool": "play_room"
}
```

Visible text reply:

```text
Times Tables at t=0.250:
Action: DRAG: TURN THE DIAL
Goal: LAND ON EXACTLY 4 LOBES
Status: DRAG:DIAL  K 7.20  MORPH  6>7 LOBES  TARGET 4
Aha beat: explore
Touch: 438 of 1232 cells answered



                     %~  ~~~*@ ** %
                   ~~~%  &    @@ %~~~~~
               ~ ~~~***&&*~~~~~~~~*******%
             ~~~~~~~~~~~~~      %@@******%*
            ~~~~~~~~~~   %     %***@*   %&&&
           ~~~@@% ~ ~ ~~~~~ **%  *  &&&&&   **
          &~     %~&@~@@@**~~~~ &&&& *@@%    @@
          &      ~    ~**@@&&&&~~~~   *%@    @
          &     &~%***&~&&& %% *  @~~~~~@@@@@%%
          &&&& &*~&&&&  ~   % %       @%~~~~%@@
          &&*&&&~&&&     ~~% * % @@#@@%%%%  ~~~
          &&& &&~@@@&&&&&&&~@@@@%  #%%% @    @@
          &&%   ~&  %@@@@%@&~&&&&&%#  %@*    %%
            &%%%~@&@@%   %@@@~%%  &#&&&& * %%
            &@@~%% && % % %%% ~@@@ #@%  &&&&@
    *     *   &~* %%%&*%%%  *  ~  *#%%@%*@@   *     *
    *     *    &*&&&&&*&&&&@*@@@~@###%%@*     *     *
    *     *     *&&%@@*%&& &*&&&&~###&& *     *     *
    *-----*-----*-----*-----*-----###---*-----*-----*
    *     *     *     *     *     ###   *     *     *
```

Selected `structuredContent` fields:

```json
{
  "action": "DRAG: TURN THE DIAL",
  "delta": {
    "cells_changed": 438,
    "changed_region": [
      10,
      2,
      46,
      21
    ],
    "ink_added": 113,
    "ink_removed": 110,
    "ink_reshaped": 215,
    "total_cells": 1232
  },
  "room": "times-tables",
  "status": "DRAG:DIAL  K 7.20  MORPH  6>7 LOBES  TARGET 4",
  "t": 0.25,
  "title": "Times Tables"
}
```
