# scribe log format, version 1

A change that a reader could notice bumps `FORMAT_VERSION` in `core/src/marker.rs` and the version here,
with a note under *History*.

## Example

From a real log; `...` marks lines left out. The item has one greater affix, so its name ends with one `\xa0`.

```
2026-12-25 20:15:51.257	@@CONNECTED
2026-12-25 20:15:51.258	@@SCRIBE format=1 plugin=1.0.0 game=3.3.1.74542 pid=2076
2026-12-25 20:16:12.146	@@STOP
2026-12-25 20:16:12.146	3.3.1.74542
...
2026-12-25 20:17:16.933	EQUIPPED
2026-12-25 20:17:16.933	[FAVORITED ITEM]. SHROUDED GIFT 
2026-12-25 20:17:16.933	Ancestral Unique Pants
2026-12-25 20:17:16.933	900 Item Power
2026-12-25 20:17:16.933	25 ( +25) Quality
2026-12-25 20:17:16.933	2,505 Armor
2026-12-25 20:17:16.933	
2026-12-25 20:17:16.933	+134 Dexterity +[100 - 121]
...
2026-12-25 20:17:42.570	@@DISCONNECTED
```

## Files

- One file per day, `%LOCALAPPDATA%\scribe\YYYY-MM-DD.log`, named by the date **of the lines in it** (local time).
  A line stamped 23:59:59.900 is in that day's file even if it is written after midnight.
- Append-only, UTF-8, no BOM, `\n` line ends. Several game sessions on one day share the file; each
  starts with `@@CONNECTED`.
- Lines are written in batches about every 250 ms. The last line may be incomplete while you read:
  keep it for the next read. After a failed write, a cut line and repeated lines are possible.

## Lines

```
YYYY-MM-DD HH:MM:SS.mmm<TAB><text>
```

- The stamp is the local wall-clock time when the game handed over the text, in milliseconds. Lines
  in one file are in the order the game sent them. Several lines can share a stamp (one panel
  opening sends 50+ in the same millisecond).
- The stamp has no UTC offset. When the clocks go back, an hour appears twice and the stamps go
  back with it.
- `<text>` is the text the game passed to the screen reader, converted from UTF-16 to UTF-8. Invalid
  UTF-16 becomes `U+FFFD`. Every `\r` or `\n` becomes `\x1f`; the game hasn't been seen to send any.
- The game's escapes (`&amp;`, `&apos;`, `&gt;`, `&lt;`, `&quot;`) are not decoded.
- Trailing spaces and no-break spaces (`\xa0`) are kept. At the end of an item name, each `\xa0` is
  one greater affix.
- An empty `<text>` is valid: the game spoke an empty string.

## Markers

Lines whose text starts with `@@` come from the plugin, not the game. Readers must skip markers
they don't know. Game text is not escaped, so a game line starting with `@@` would look like a marker;
the game hasn't been seen to send one.

| text | meaning |
|---|---|
| `@@CONNECTED` | the plugin was loaded, once per game process: at game start, or when the screen reader is first switched on |
| `@@SCRIBE format=1 plugin=1.0.0 game=3.2.3.73883 pid=1832` | soon after `@@CONNECTED`; game lines may come between: log format, plugin version, game build (`unknown` if unreadable), process id. Space-separated `key=value`; readers ignore keys they don't know |
| `@@STOP` | the game interrupted speech: what follows is a new screen or tooltip |
| `@@BRL <text>` | text the game sent to a braille display |
| `@@DROPPED <n>` | `n` bytes of lines were lost here: 32 MB was already waiting to be written |
| `@@DISCONNECTED` | the game is quitting. Missing if the game crashed or was killed |

The screen reader being switched off in game writes nothing: the game just stops sending text.

## History

- **1** (2026-10-26): first version.
