# Emberfall

A 2D top-down open-world RPG in a dark northern setting, written in Rust with [Bevy](https://bevy.org).

Create a hero, carry a lantern through a gloomy generated world and take on quests for the people
scattered across it.

## The world

The world is an island with a ragged coast and open sea all around it. The open country is one
continuous map without loading screens. In the middle are
the Heartlands and Greenwood with their villages and farms, and around them the spider-ridden
Gloomwood, the Black Fen, the burning Ashlands, the Barrow Moors and the Frozen North with its wyrm.
Further out lie the golden Amberwood in the west, the Drowned Coast and the desert of the Sunscar in
the south, the Windplains in the east, the Shattered Peaks in the north-east and the nearly empty Pale
Waste. The name of a region appears on entering it.

The walled cities are maps of their own behind a gate: Aldermark, Saltmere and Frosthold in the old
lands, and Elarion, Greywater, Qaresh, Ironmoor and Highspire beyond them. Every building in cities,
villages and farms can be entered: stand at the door and press the interact key. Caves are maps of
their own as well: six chambers in the rock, and the deeper, the worse.

No two cities are alike: each has its own quarters, streets and way of building. People run errands by
day, and sellers shout at their stalls until they cover them up in the evening. A sign tells what is sold
at a stall or in a shop, and guilds hang out their banners. Whoever looks behind the houses finds three
hidden corners in every city, with something in them.

The map (M) is empty at first. It fills in as far as you have travelled, and places appear once you
have found them or a quest has told you about them. It shows the surroundings or the whole world.
On both, a golden point marks your goal, or the direction it lies in if it is too far away. A small map
in the corner shows what is close by, with the same point; N puts that map away.

Signposts stand where roads meet, along them and here and there in the wilds, in every country. Press the
interact key next to one to read which places lie ahead, in which direction and how many paces away.

Farms have horses, and orchards with apples to pick; apple trees also grow wild in the meadows. Apples
heal a little, and horses like them.

Every city has stables, under a golden horseshoe. From six in the morning to ten at night, a groom sells
three kinds of horses there: the dearer, the faster. Get on and off with E, or jump off with the key for
dashing. On horseback you are about twice as fast as on foot, less so between trees, but you cannot fight.
The horse comes along through gates and by waylight, and waits outside of houses, caves and boats. It
stays where you left it, and the map shows where that is. Any stable fetches it for a few coins.

## The war

Orcs come over the sea and mean to stay. They have five camps on the coasts of the old country, and a dragon
flies ahead of them. Every now and then, when you have walked far enough through the open country, a boat of
them finds you; the more experienced you are, the more of them there are. That goes on until their warlord
is dead.

Their own land lies overseas in the east and is about half as large as the old one: the Red Shore, the
Stumplands, where a forest was turned into ships, the Forgelands and the Howling Ridge. There are no foes
more dangerous. Near the pier at Landfall lies Lastanchor, a village of people who have got away; its smith
trades, and whoever falls over there wakes up there.

## The sea

Six harbours have a boat: Saltmere Quay in the east, Gull's Landing beyond Greywater, Dhow Harbour in the
Sunscar, Icebreak Landing in the far north, Eastwatch beyond Ironmoor, from where one crosses to the orcs,
and Landfall on their side. Get in with E, steer with the keys for walking and
step ashore with E wherever there is land. The boat waits where you left it, and the map shows it. If
you come back to its harbour without it, somebody has rowed it home. Companions come along.

Four islands lie out there that only a boat leads to. They take a while to cross, people and worse live
there, and each has a cave underneath. The map leaves the waters around them dark until you have been
there. While a quest leads to an island, the display in the top right corner shows the way to the boat
first.

## Day and night

A day lasts half an hour, and the clock in the top right corner shows the time. People have a life of
their own: they work, go home and sleep, and so do most of the things that want to kill you. Nobody
tells you who is up when. Look at the windows, listen to the people in the street and remember where
you have knocked in vain. If you have to wait for the morning, there are inns, hay and campfires.

## On the road

Travellers, pilgrims, couriers and pedlars walk the roads from place to place, and hunters go through the
woods by day. Talk to them: some say where they are going, some have heard of something that is worth a
quest, and pedlars sell potions. Few are on their way by night. In the country of the orcs, one only meets
those who have got away.

Every now and then something happens out there, and what it is depends on the country and the hour. Robbers
want gold: pay, refuse and hope that they think better of it, or strike before they have finished talking.
Somebody runs from a pack of wolves, and is grateful to whoever stops it. Somebody lies by the wayside and
needs a health potion, or only says so.

## Waylights

Once, every city had a light through which one could step into any other. In Aldermark, the last clerk
of the Office of Ways would like to know why they went out. Whoever helps her through three quests, from
level 3 to level 7, gets a permit: from then on, the map has a row for travelling by waylight.

The light only leads to cities that you have entered before; the first time, you have to walk. It does
not reach a boat, and it does not work while something is after you.

## Quests

There are more than 230 quests, and every city has its own. Some are short: kill, fetch, deliver. Others are
investigations: question witnesses, search huts, woods and caves, read what you find and decide how
it ends. Decisions lead to different endings, and some of them change who is still around
afterwards.

- Every new hero comes back from the dead. How that happened is told once, in half a minute, before the
  game begins; it cannot be skipped.
- The main story begins in Hearthvale, just after orcs have attacked it with a dragon ahead of them. It
  leads to the dragon, to the camps on the coast, to the dead, who do not stay in their graves without
  the dragon, and over the sea to the warlord, at level 30. He would like the dead to row for him, and
  nobody gets to fight him before that is settled. The first quest teaches the game and shows the keys on
  the way. The quest log and the display in the top right corner say with whom the story goes on.
- **!** above somebody means a new quest, **?** that a quest needs them. Some people call out to you as
  you pass. Some only trust a hero of a certain level.
- Eight quests lead to the islands and under them. Some stay on one island; others begin on the mainland,
  or send you back there with what you have found.
- In the far countries, more than twenty quests begin without anybody asking: with a letter on a body, a dead
  rider by the wayside, a skull with fresh paint. Look at what gives off a faint light, and search
  the fallen. Some strangers in the cities have heard of such things.
- Long quests wait for heroes from level 12 on. Six of them belong to the main story and tell what the
  wyrm had been guarding before the orcs put a collar on it.
  Their foes are far stronger than what roams the land.
- Not everybody who is kind to you is a friend. Some turn on you, and there are hints for those who look
  closely.
- The quest log only holds what you have seen. Who is to blame is for you to say, and you can be wrong.
- Some people travel and fight with you for a while, and on the road you may be followed.
- The display in the top right corner names the quest you follow and the way to the closest of its tasks;
  T puts it away. What there is to do is in the quest log (L). Things to examine give off a faint light.
- Conversations go line by line, with the faces of both speakers.
- If you get no closer to your goal for a few minutes, your hero remembers what there was to do.
- The quest log (L, or in the pause menu) keeps active and completed quests apart; left and right switch
  between them. Each quest has its story so far, its tasks and everything that was said, by whom, and
  what you answered. A golden point marks the quest you follow. You can follow another one at any time,
  or go back to the main story.
- The pack (I) has slots for weapons, potions and quest items. Choose a letter to read it; letters are
  kept after the quest is over.

## Guilds

Some cities have a guild with a hall of its own: hunters, mages, mercenaries, wayfinders, and ropemakers
who have never made a rope. Each has a line of quests that are done one after another. The first one makes
you a member, every further one raises your rank, and each rank makes you a little better at what the
guild does. You can belong to all of them. The quest log leads to a page that shows where you stand and
what comes next.

## Crime and the watch

Breaking into a house or a strongbox is a crime when somebody who is awake sees it, and so is going
through the pockets of the unconscious. Whoever catches your hand in their purse calls for the watch in
any case, and so does whoever you attack. Every city keeps its own list and answers for the villages
around it; in the wilds, nobody does. What you owe is shown below the clock and sinks a little every day.

Guards walk the streets of the cities. If you owe a little, they stop you: pay, go with them or resist.
If you owe a lot, they draw their swords on sight and traders sell you nothing, but you can still walk up
to a guard and give yourself up. The cell costs one to three days and whatever you have practised since an
attribute last rose, and leaves you with a clean list. Somebody who can pick locks can also leave early.
Named guards, such as those at the gates, take your gold as well.

Weapons never hit bystanders. To attack somebody, talk to them and choose it below the farewell; the game
asks once more. Nobody dies of it: whoever loses lies there for two minutes and then goes on with their
day, and if it is you, you wake up in the cell. There is hardly any experience in it. Children cannot be
attacked.

The ropemakers make a bounty disappear for less than it says, and for even less with every rank. They do
not do that for five days after you have knocked down somebody who is not a guard.

## Run

```sh
cargo run --release
```

### As a Mac app

```sh
./scripts/build-dmg.sh
```

builds `target/dmg/Emberfall-<version>-<arch>.dmg` for the kind of Mac it runs on. Open it and drag
Emberfall into Applications. The app is not notarized by Apple, so a Mac that downloaded it blocks
the first start; allow it under System Settings > Privacy & Security > Open Anyway.

Publishing a GitHub release builds the same file for Apple Silicon and attaches it. The tag has to be
`v` and the version in `Cargo.toml`, such as `v0.1.0`.

## Your hero

- **Gender:** man or woman. **Race:** human (+health, +strength) or elf (+mana, +speed).
- **Class:** each class starts with higher attributes and deals 25 % more damage with its weapons.

| Class     | Strong in         | Weapons                                |
|-----------|-------------------|----------------------------------------|
| Mage      | Mana, spirit      | Fire, lightning and wind staffs        |
| Archer    | Speed             | Bows                                   |
| Swordsman | Health, strength  | One- and two-handed swords             |
| Samurai   | Balanced, fast    | Two swords at once (samurai only)      |

Health and mana set the size of your reserves. Mana also drives spell damage, strength drives
blades and bows, and speed drives walking, attack rate and bows. Mana returns by itself a moment
after the last spell; spirit makes it return sooner and faster.

You set out with a single worn weapon, ten gold and one potion. Better weapons have to be found or
bought:

- **Chests** in camps, caves and ruins hold weapons that suit your class. The worst places hold
  legendary ones.
- **Fallen foes** stay where they fell for a day. Nothing of theirs comes to you by itself: search the
  body with E and take one thing, everything (E again) or nothing. People carry gold and sometimes a
  weapon, a potion, ember ore or something written.
- **Beasts** leave pelts, silk, stings, claws and the like, which weapon traders buy. Bears sometimes
  leave a hide as well. Whoever improves weapons also makes a coat out of three of them, which keeps
  off a part of every blow.
- **Smiths and weapon traders** improve a weapon up to five times for gold and ember ore, and buy what
  you no longer need.

Foes are stronger the further you get from the Heartlands, and what they carry is better.

Attributes rise in three ways:

- **Use:** walking makes you faster, blows and arrows that hit make you stronger, spells that hit
  deepen your mana, wounds harden you, and mana that returns trains the spirit. Every step takes
  longer than the last; the pack shows how close the next one is.
- **Trainers:** masters across the world each teach one attribute for gold. Every lesson
  raises the price of the next.
- **Shrines:** hidden in the wilds, each blesses an attribute once.

Every level grants a skill point, and every level takes longer than the one before. Teachers in the
cities, and a few in villages and lonely huts, unlock a skill for a point and some gold. Most skills
have further ranks, which take a point each. The skill page shows a sign for every skill, faint until
it is learned and with a golden frame while it can be deepened; choose one to see its ranks:

| Skill       | Taught in             | Ranks | What it does                              |
|-------------|-----------------------|-------|-------------------------------------------|
| Theft       | Aldermark, Saltmere   | 1     | Try to pick the pocket of whoever you talk to |
| Keen Eye    | Aldermark             | 3     | Some blows do double damage               |
| Bloodthirst | Frosthold             | 3     | Slain foes give back health               |
| Meditation  | Elarion               | 3     | Mana returns faster                       |
| Scavenging  | Elarion               | 3     | The fallen carry more                     |
| Alchemy     | Greywater             | 3     | Potions restore more                      |
| Haggling    | Qaresh                | 3     | Better prices                             |
| Pathfinding | Qaresh                | 2     | Uncovers more of the map                  |
| Iron Skin   | Ironmoor              | 3     | Less damage taken                         |
| Quick Step  | Ironmoor              | 2     | Dash again sooner                         |
| Discipline  | Highspire             | 2     | Attributes grow faster                    |
| Lockpicking | Hearthvale            | 1     | Opens strongboxes and locked doors        |
| Sneaking    | Trapper's Cabin       | 3     | Foes notice you later                     |
| Ambush      | Warden's Lodge        | 3     | More damage to foes that suspect nothing  |
| Persuasion  | Kestrel Ford          | 3     | Quests pay more gold                      |
| Stubbornness | World's End          | 1     | Survive one deadly blow a day             |
| Leadership  | Windhollow            | 3     | Companions hit harder                     |
| Taming      | Hunter's Lodge        | 3     | Win over beasts with a rope               |
| Wayfaring   | Caravan's End         | 3     | Walk faster                               |
| Toughness   | Pinehollow            | 3     | Wounds close faster                       |
| Parrying    | Saltmeadow Farm       | 3     | Swordsman: some blows do nothing          |
| Piercing Arrows | Whaler's Hut      | 2     | Archer: arrows fly on through foes        |
| Focus       | Astronomer's Hut      | 3     | Mage: spells cost less mana               |
| Flurry      | World's End           | 3     | Samurai: attack sooner again              |

Taming starts with a rope, thrown at wolves, later also at spiders and scorpions and in the end at
bears. It works or the beast tears itself loose; the weaker the beast and the higher the rank, the
better the chance. A tamed beast follows you everywhere and fights at your side until you tame
another one.

A theft works or it does not. If it fails, that person is careful until the next day and, unless they were
asleep, calls for the watch; if it works, their pockets are empty for good. Children are left alone.

Trails that leave the roads show as gaps between the trees. They lead to places worth finding.

## Controls

| Default key      | Action                     |
|------------------|----------------------------|
| WASD / arrows    | Walk                       |
| J or left mouse  | Attack (hold)              |
| Mouse            | Aim blades                 |
| Left Shift       | Dash, untouchable meanwhile |
| E                | Talk, open, pick, search, sleep, enter and leave, board a boat |
| X                | Switch between primary and secondary weapon |
| 1-9              | Draw a weapon by its place in the pack |
| Q / R / C / F    | Use what lies in the four slots: at first health potions, mana potions, apples and, once you know how to tame beasts, the rope |
| I / L / M        | Pack / quest log / map     |
| K                | Skills                     |
| N                | Small map on or off        |
| T                | Way to the goal on or off  |
| P                | Save                       |
| Esc              | Pause, close               |

Change any of these under **Settings > Keys** in the title or pause menu, except for the mouse, arrows, 1-9
and Esc. A key that is already in use is swapped. The choice is kept in `keys.json` beside the saves
and applies to every hero.

The bottom right corner shows your two weapons, the one in hand in a golden frame, and the four slots with
their keys and how much is left. The same slots are at the bottom of the pack (I): choose one there to put
something else into it.

Whatever you would talk to, open or pick with E has a bright outline.

Bows, magic and mages aim at the nearest foe in sight, marked by a ring on the ground. Every kind
of country, cities, villages, houses, caves, ruins and the land of the orcs have music of their own, and under the
open sky it gives way to a more threatening one when it gets dark. Foes call out when
they notice you, and in a fight somebody shouts now and then. All sounds are made in code, like the music.

**Settings** in the title or pause menu sets the volume of music and sounds and turns full screen, the
small map, the way to the goal and autosave on and off. The choice is kept in `settings.json` beside the saves and
applies to every hero.

Menus work with the mouse, with the arrow keys and Enter, or with the keys for walking and E, so the
left hand can stay on WASD.

## Heroes and saves

The title screen has six slots, each with a hero and a world of their own, so several runs can
exist side by side. A new hero is saved on creation. **Delete a hero** on the title
screen, or **Delete** on the page of a hero, removes one after asking.

The game saves on its own when the hero arrives somewhere (through a door, after sleeping), when a
quest ends, once a minute and on quitting. It waits while something is after the hero, except on
quitting, and never saves a fallen one. This writes to the same slot as saving by hand. Who wants to
go back to their own saves can turn **Autosave** off in the settings.

Every slot is a versioned JSON file, `hero-1.json` to `hero-6.json`, in
`~/Library/Application Support/emberfall` on macOS, `$XDG_DATA_HOME/emberfall` (or
`~/.local/share/emberfall`) on Linux and `%APPDATA%\emberfall` on Windows. Saves from 0.1.0 on
can be loaded; older ones are refused.

## Website

`site` is the landing page, https://janmarkuslanger.github.io/emberfall/: plain HTML, CSS and
JavaScript without a build step. Its pictures and its videos were recorded from the game.
`media/music.mp3` blends three pieces from `src/music`: the woods, the city and the coast.
Every push to `main` that changes it publishes it on GitHub Pages. To look at it locally:

```sh
python3 -m http.server -d site
```

## Code

- `crates/core`: the rules, free of engine and I/O. Heroes, weapons, foes, world generation,
  quests and the save schema.
- `crates/game`: the Bevy side. Rendering, input, real-time combat, menus and the save files. All
  graphics are drawn (`src/art`) and all music is composed (`src/music`) in code; the only
  asset file is the app icon, `scripts/icon.png`.

The world consists of areas (`AreaId`): the outdoors and a map per city, building and cave. Each
is generated from the seed of the hero when entered, and portals connect them. Only the outdoors
stays in memory. City plans are tables in `world/city_plans.rs`; rooms are drawn as text in
`world/interior.rs`.

New quests, items, places, people, weapons and foes are entries in the tables in `crates/core/src`.
The texts of the quests are in `quest/tales`. A quest consists of stages, a stage of tasks that can be
done in any order; the types are in `quest/mod.rs`. The tests play every quest to each of its endings
and check that every person and clue can be reached.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
```

Every pull request runs both, and `cargo fmt --check`.
