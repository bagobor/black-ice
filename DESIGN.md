# Black Ice 0.4 · Gameplay review

## The strongest tactic was also the least interesting

In the earlier scripted run, the player stopped walking whenever a target came into view. In the Null Core it stood near the entrance, used Arc against the Warden and survived. The log showed the same position at frames 1,560 and 1,680, then a boss kill at 1,781. That strategy skipped most of the arena and made the dash, rooftops and other weapons easy to ignore.

The script aims more accurately than most players. Its win exposed a rule problem. It tells us little about how hard a first playthrough feels.

## Four decisions worth making

| Earlier problem | What the player decides now | Remaining risk |
|---|---|---|
| Ranged kills healed you from safety. | Leave a charge behind or cross the room within eight seconds for health, dash and an Arc shot. Shatter up close for a larger heal. | A drop near a doorway can pull the player into an ambush. |
| Unlimited Arc and a single cooldown made switching feel sluggish. | Spend one of three Arc shots on lined-up enemies, interrupt a windup with Pulse or close in with Nova. Each weapon recovers independently. | The automatic return to Pulse can surprise someone watching the enemy instead of the charge count. |
| Four enemies activated together on entry to each wing. | Face the first pair on the bridge or approach from a rooftop with overdrive. The next pair waits for a deeper crossing. Recent damage and low health delay that response for up to six seconds. | The layout and spawn groups remain authored. Repeat players can learn them. |
| The Warden fight rewarded staying at the entrance. | At half health, cross to a cyan relay for full health or an amber one for ten seconds of extra damage. Either choice opens the last phase and summons two enemies. | Healing may be the obvious choice at low integrity. The boss pauses while shielded, so experienced players can take time to plan. |

## Read, evade, punish

The old Hound could redirect mid-leap. Touching a monster could cause damage without an attack. Now the Hound crouches, commits to the marked line, leaps once and recovers. A second Hound waits for the first to land. A late sidestep leaves the player close enough to shatter it.

Sentinels strafe at midrange. Oracles back away and fan out five bolts. The Warden fires two offset volleys, then raises both arms for a marked floor strike. The player can jump, dash or leave the ring. The final phase shortens the Warden's downtime and adds two projectiles per volley.

Monsters investigate the last place they saw or heard the player. They can see across a gap while taking a separate walkable route. A red edge marker warns about a windup outside the forward view.

## What informed the changes

- In [Embracing Push Forward Combat in DOOM](https://www.gdcvault.com/play/1024940/Embracing-Push-Forward-), id Software describes making enemies the source of resources. Black Ice uses short-lived pickups and an immediate melee reward. [Bethesda’s campaign account](https://bethesda.net/en-US/news/inside-doom%27s-brutally-fast-single-player-campaign) also describes fast weapon changes.
- In [The AI Systems of Left 4 Dead](https://cdn.cloudflare.steamstatic.com/apps/valve/2009/ai_systems_of_l4d_mike_booth.pdf), Michael Booth describes varying pressure with player intensity. Here, health, recent damage and position control a single reinforcement delay in each wing.
- [Enemy Attacks and Telegraphing](https://www.gamedeveloper.com/design/enemy-attacks-and-telegraphing) discusses conveying threats through body language, sound and visuals. Each monster now has a distinct silhouette change, a sound cue and a visible attack path or charge.
- [The Level Design Book on encounters](https://book.leveldesignbook.com/process/combat/encounter) discusses the relationship between timing, space and player actions. The two rooftop caches and the relay choice give the longer paths a purpose.

## Evidence and limits

The scripted campaigns took different routes through both wings and chose different relays. Both recovered the secret recording and reached an ending. The attack test checked moving joints on the loaded Blender models and verified that late movement avoided a Sentinel shot, a Hound leap and a Warden slam. A separate test checked that all four models still break apart and leave no persistent fragments.

These tests check mechanics. A useful human playtest would record whether a new player recognizes the Hound's commitment, notices a charge before it expires and understands the relay choice without reading the guide. If players routinely miss all three, improve the cues before increasing enemy damage.
