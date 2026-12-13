# Black Ice / The game prompt

The [reusable prompt](#reusable-prompt) combines 17 requests with design decisions from the playable prototype. The [original requests](#original-requests) follow in order.

## Reusable prompt

Build, run and playtest **Black Ice / Null Cathedral**, an original single-player horror FPS set inside an abandoned computer network. Use Rust and Bevy for gameplay and rendering. Create the models in Blender, export GLBs and include both editable scenes and runtime assets. A player should be able to build and play without installing Blender.

### Make movement a survival decision

Use the pace and resource pressure of *DOOM (2016)* as a design reference. Create original characters, environments, sounds and animations. Give the player a jump, a directional dash and three weapons with independent cooldowns. Pulse interrupts a windup, Nova rewards closing the gap and Arc pierces a line of enemies but carries three charges. Ranged kills leave short-lived supplies where the monster fell. A close-range shatter restores health and resets the dash on the spot.

Let monsters burst into view with a flash. Animate anticipation, commitment and recovery so a player can learn when to dodge. Match hit effects to the impact and break defeated monsters into glowing fragments. Stop their attacks and collision on death.

Give squads local awareness. A sighting lets nearby monsters investigate. Each attacker needs its own clear view to begin an attack. Hounds flank from opposite sides and take turns leaping. Sentinels and Oracles move to clear firing lanes and cover each other. The Warden alternates volleys with a marked ground slam. At half health, make the player cross the arena to choose between a healing relay and a damage boost.

### Give each place a purpose

Your twin Mara died nine years ago. Tonight she called from the cathedral. Follow both halves of her call through the Archive and Choir, then board Line 09. Recover Syl’s operator logs and decide whether to broadcast the missing passengers’ names. Let the recordings and the player’s final answer to Mara affect the ending. Use five skippable in-engine scenes with music and subtitles.

Expand the original maps tenfold in connected floor area. Aim for 1,980 walkable four-metre squares in Null Cathedral and 1,520 on Line 09. Design 12 Cathedral districts and nine Line 09 districts. Let the player finish any two jobs on each map to progress. Give the other routes rewards, secrets and shortcuts. Use the same floor plans for movement, sight, pursuit and the atlas.

Vary the routes, hazards and scale. In Service Veins, dodge steam between two valves. In the Tenements, search apartment 07 for a key and reach the intercom in 14A. In the Spillway, take the dry catwalks or risk the water to drain the basin. In the Needle, climb 36.8 metres around an open shaft. Connect quieter passages to exposed bridges and broad arenas.

Let players restore power, collect an access key at Last Platform, dismantle a pump in the Glass Garden and ride a lift to overload the Belfry regulator. Add breakable crates, explosive flux pods, timed switches and defense objectives. Give players a journal, route markers, linked checkpoints and fast travel.

### Carry the horror through light and sound

Set cyan, amber and violet lights against black ice. Use bloom, fog, moving trains, fans and flickering signs. Keep combat warnings legible against the glow. Place calls, claws and impacts in stereo space. Soften sounds behind walls and distinguish footsteps on steel and in water.

Build an original adaptive score around Mara’s three knocks. Keep six stereo parts on one clock. Bring out a low choir in tunnels, a bright synth high above the city and percussion as enemies close in. Drop the drums during the Warden’s shield phase. Leave room for attack warnings and the story cues.

### Verify and deliver

Run the game between changes. Research encounter pacing and combat readability, cite sources and test whether standing still can win a fight. Revise weak encounters. Play both campaign routes, exercise death and retry, check the district objectives and verify that the music loops without drift. Report which checks used simulated input and what still needs human playtesting.

Include the source, runtime assets, Blender scripts and player guide. Run formatting, Clippy and the release tests. Package the Apple Silicon Mac app as a ZIP and build an Arch Linux x86_64 package in `.pkg.tar.zst` format. Test installation and asset loading outside the source folder. Publish the project on GitHub with release downloads, checksums, gameplay clips and a soundtrack preview.

## Original requests

The requests below retain their original wording and spelling. The two requests to run the game mark separate playtest rounds.

1. > use rust, bevy, blender - create a modern FPS horror game prototype - with elements of doom 2016 gameplay, in a cyberspace settings - neon cyberpunk visuals, glow, black ice, etc.

2. > run it

3. > improve sounds effect, hit effects add more weapons and more monster types, add a story line and make a more sofisticated game map - with elements of exploration and horrow.

4. > enemies should just pop up - and on kill it should have dead/desintegration animation.

5. > add cinematic cut scenes, update map to have some open spaces, bridges, etc, add some animated passive elements on game levels

6. > better but improve monsters attack animations and AI

7. > critically re-evaluate the gameplay, make it more interesting based on the well established gamedesign priciples, use internet search

8. > run it

9. > add more storyline development and 3 more locations.

10. > update level and game design to include: add destuctible object to maps and objecct that could explode on destruction, add lift and stairs, update missions to add actions like 'turn something on' on 'find an collect and access key' or 'collect journal logs of the last operator', 'disample cooling pump', overload energy regulator

11. > make maps more complex and 10x bigger

12. > why all locations structure looks pretty much the same?

13. > do these improvements

14. > improve sound effects and mosters behavior AI, the should act as a team vs player

15. > improve game music, it should support the visual style

16. > create a github project for this games, and publish it there

17. > publish linux arch compatible game package as well for x64 platform
