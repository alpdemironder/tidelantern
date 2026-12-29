# Tidelantern

A first-person ocean survival game in Rust, drawn with WebGL2. The simulation, models, textures and renderer are all generated in code; there are no asset files.

## Playing

- New game opens the character screen: your name, diving suit (colours, patterns, gloves, badge), helmet (shape, metal, window glass, crest), gear (tanks, cape, scarf) and body. The helmet stays on and its glass is mirrored, so no face is shown. It is saved in the browser and can be changed from the menu.
- Playing together: up to four aboard one raft. On claude.ai one player opens the raft and the others type its five-letter code. In the Android app everybody must be on the same Wi-Fi. The two do not mix. The raft lives with whoever opened it; what a friend carried waits there for their return.
- Signed in on claude.ai, your name, character and saves are kept in your account; elsewhere they stay on the device.
- Steering: a wheel, sails and an ember engine move the raft through an endless seeded sea. Wind, wake, running aground and whirlpools all act on it.
- Small map in the corner: land, raft, camp, animals, friends and your mark, with ahead always up. N or the menu hides it.
- Sea chart (M): known places, wind, course line. Choose a place to put it on the compass.
- Five old places (sunken city, drift ice, bone bank, lagoon, ship graveyard), each with a beacon that gives a lasting gift. The Tollkeeper trades pearls. All five beacons open the way into the Howl, the storm where the story ends.
- Seven kinds of common island: woodland coast, dunes, old ruins, mangrove marsh, volcano, snowy pine forest and red rock coast. Animals: nine kinds, from shore crabs and marsh grazers to the horned mirehorn, the sailback, the buried sandmaw and the needlejaw that hunts divers. Each walks, feeds, strikes and falls in its own way. Hunters draw back before they strike, and sailbacks circle while one of them comes in.
- Five kinds of sea bed: kelp forest, glow garden, ship graveyard, black chimneys and sunken court, and the Blue Hole, a shaft 30 m deep that needs a deep collar. Air vents and old diving bells refill the air bar. Vaults open to the cutter.
- Three kinds of great island, four times the area of the others, with level ground for a camp: the High Meadow, the Red Mesa and the Long Crescent. One is on the chart from the start.
- Two mainlands, a green one and a desert one, each about four times a great island, with hills, lakes and waterways.
- Digging: the pick and the drill cut into any island. Seven kinds of ore lie in veins; kegs blast rock; props, rails, a shaft lift, a drill rig and a smelter make a mine of it. Some islands hold old mines.
- Old buildings: ten kinds, with chests and books. Their 36 pages fill six chapters of the journal (L), and a finished chapter teaches something.
- Gates: wake old ones with a pearl, or build your own. Travelling takes the raft and everybody along.
- Bases: a base stone turns a camp into a base with five levels. One of them is the main base.
- Boats: a slipway builds a skiff, a sail cutter, an ember launch and a diving pod. Friends can sit in the same boat. Boats left near the raft are tied to it.
- Other ships: hulls adrift, pilgrims who trade, and wreckers who come at night. Rare on purpose.
- Pack and crates (I): 16 to 32 slots. Building and making use what is in the crates of the raft or the camp you stand in.
- Making (J, or use a workbench, kiln or galley): 39 recipes for materials, tools, weapons, gear and food.
- Weapons (2, again to change): lance with a wound-up lunge, glaive that sweeps, caster with three kinds of dart. Tools and weapons have better versions.
- Machines run on windmills: condenser, hothouse, dredge, arc lamp.
- Building: 118 entries, nine of them whole buildings. Furniture stands anywhere, at any angle, on tables and walls too, and can be moved later.
- Options: sound, look speed, field of view, text size, left-handed touch, and the rules of a world (danger, day length, hunger, free building).
- Keys while building: R turns the piece in hand, or the one in view if it already stands, in twelve steps; Shift+R turns it back. Walls and ramps go round the six sides of a hex. Hold to keep building, T mirrors 2, 3 or 6 ways, C picks a colour, V copies the piece in view, Z undoes.
- Camps: any piece except the sailing gear can be built on land. Decks dig into a slope or stand on posts. Crates, stations and power in a camp work on their own, crops keep growing while you are away, and firelight keeps animals off.
- G anchors, X shows your character, H opens the help page.

## Build

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version 0.2.131
    ./build.sh        # writes dist/index.html, one page
    cargo test        # simulation and model tests

Serve `dist` over HTTP (`python3 -m http.server -d dist`) so saves persist. Opened from disk the game runs, but in testing its save did not always survive a reload.

## Android

    rustup target add aarch64-linux-android armv7-linux-androideabi
    NDK=... BT=.../build-tools/36.0.0 PLATFORM=.../platforms/android-34 KEY=my.keystore KEY_PASS=... ./android/build.sh   # dist/tidelantern.apk

Rules and renderer are the same Rust code, compiled for the phone's processor and drawing with OpenGL ES 3. The menus and gauges are `web/index.html` in a see-through WebView on top, with `android/shim.js` in place of the wasm module. Android 8 or later. The network permissions are only used to play with friends on the same Wi-Fi (`src/lan.rs`: TCP and UDP port 47815). Keep the keystore: updates must be signed with the same one.

## Layout

| File | What it does |
| --- | --- |
| `src/world.rs` | Rules: raft, building, tether, veilrays, swimming, weather, survival, goals, saving |
| `src/camp.rs` | Building on land: the camp's own grid, digging, turning pieces, keeping camps while away |
| `src/loose.rs`, `src/decor.rs` | Pieces placed freely, and models of the furnishings |
| `src/dig.rs`, `src/mine.rs`, `src/miner.rs` | Diggable ground and ore, old mines, mining gear |
| `src/plans.rs`, `src/ruins.rs`, `src/lore.rs` | Old buildings: plans, models, and the pages in them |
| `src/gates.rs`, `src/roadworks.rs`, `src/plots.rs` | Gates and bases, their models, and whole buildings |
| `src/boats.rs`, `src/ships.rs` | Boats to steer and ships that pass, and their models |
| `src/coop.rs` | Friends aboard: what the owner of the raft and each guest tell each other |
| `src/lan.rs` | The same messages over Wi-Fi, for the app |
| `src/shaders/beasts.glsl` | Joints and movement of every animal |
| `src/items.rs`, `src/keep.rs` | Things, bags and recipes; crates, making, machines, weapons |
| `src/beasts.rs` | How animals live, hunt and flee |
| `src/pose.rs` | The character's skeleton: strides, swimming, holding things |
| `src/more.rs` | Models for stations, machines, weapons, newer animals and the sea bed |
| `src/homes.rs` | Models for camps: walls, roofs, garden, furniture |
| `src/chart.rs` | The sea chart: which place lies in which 440 m cell |
| `src/craft.rs` | Models for sailing and the new places |
| `src/island.rs` | Procedural islands: height field, biomes, sea beds, plants, ruins, animals |
| `src/mesh.rs` | Mesh builder, raft pieces, props |
| `src/nature.rs` | Animals sculpted as distance fields, fur shells, trees grown branch by branch, rock |
| `src/human.rs` | The character: 40 settings to a sculpted body, face, hair strands and diving suit |
| `src/scene.rs` | World to instances, lights, time-of-day palette and grade |
| `src/render.rs` | Render passes |
| `src/shaders/` | GLSL |
| `src/game.rs` | One running game, behind the calls the page makes |
| `src/native.rs` | Android side: call queue, GL thread, JNI |
| `android/` | Java window, manifest, icon, build script |
| `web/index.html` | HUD, build menu, input, synthesised sound |
| Saves | The running game saves itself under `tidelantern-1`; the player's own saves are `tidelantern-1-s-<id>`, listed in `tidelantern-1-list` |
| `web/pieces.js` | Draws the build menu's pictures from the game's own models into `web/pieces.webp`; run it after changing a piece |

## Rendering

- Volumetric light: `vol.frag` marches the shadow map for sun shafts, adds lantern halos and the lens beam
- Procedural instancing: `pads.vert`, `motes.vert`, `grass.vert` and `rain.vert` place everything from `gl_InstanceID`
- Planar reflections: the scene is drawn mirrored in the water plane, then sampled in `water.frag`
- Colour grading: `grade.frag`, lift / gamma / gain and saturation blended across day, dusk and night
- PBR textures: `texgen.frag` draws 18 tileable layers at start (albedo, metalness, normal, roughness, occlusion)
- Islands: `terrain.*` blends sand, moss and rock; `water.frag` adds shallows, caustics and breaking foam
- Two shadow cascades, screen-space ambient occlusion (`ao.frag`, medium quality and up), storms with rain and lightning, underwater fog and light shafts
- Grass: `grass.vert` lays three rings of tufts round the camera from the height field; stems are cut in `grass.frag`
- Wind: one gust field (`windAt` in `common.glsl`) bends grass, trees, hair and drifting seeds together
- Level of detail: twigs, half the leaves and fur shells are drawn only within 18 m; shadows and reflections never draw them

## Download site

`docs/` is a static site with the Android app and the browser version, made for GitHub Pages (Settings, Pages, branch `main`, folder `/docs`). After a release, copy `dist/tidelantern.apk` to `docs/` and `dist/index.html` to `docs/play/`. Fonts: Reem Kufi and Rubik, SIL Open Font License.
