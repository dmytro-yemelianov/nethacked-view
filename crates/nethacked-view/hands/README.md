# The hero's hands

Our own pictures, drawn by FLUX.1-schnell (mflux, 4 bits, 512 × 512, 4 steps)
from the words below, and made into `.hand` files (`src/fist.rs` tells the
format) by

    nethacked-view-art --mode hand <options> raw.png --out <name>.hand

The dark ground of the steel and leather pictures was first filled with plain
green (0, 160, 0) from the picture's edges, and the black leather was made
brown.

A hand has the grid of the thing it holds (64 pixels to a picture's side) and
every second shade of two ramps of the palette, so that it is of one piece
with the sprites.

`skin-grip` and `skin-back` are a man's arm. `tools/sprites/races.py` makes of
them the bare hands of every race and sex, `<race>[-f]-grip.hand` and
`-back.hand`, and gives the options below itself.

## skin-grip

Seed 11, options `--fist 262,170 --turn -45`.

> One man's right arm raised, forearm rising from the bottom edge, closed fist at the top, seen from the back of the hand, four curled fingers with knuckles, five digits, anatomically correct. Painted sprite for a 1990s first-person fantasy game, digitized realistic painting, smooth volumetric shading, warm light from above, deep brown shadows, visible knuckles, tendons and veins, natural tan skin, no outline. Plain flat solid green background (#00FF00), completely empty. No text, no border, no sleeve, no jewelry, no second hand, no weapon.

## skin-back

Seed 11, options `--mirror --fist 268,175 --turn -30`.

> First-person view of my own right hand: one muscular man's right forearm coming in from the lower right corner, tight closed fist seen from the back and thumb side, as if gripping an invisible sword handle, thumb wrapped over the fingers. Painted sprite for a 1990s first-person fantasy game, digitized realistic painting, smooth volumetric shading, warm light from above, deep brown shadows, visible knuckles, tendons and veins, natural tan skin, no outline. Plain flat solid green background (#00FF00), completely empty. No text, no border, no sleeve, no jewelry, no second hand, no weapon.

## steel-grip

Seed 3, options `--mirror --fist 285,156 --turn -34 --cover steel --light 1.0`.

> A knight's steel gauntlet clenched into a tight fist, raised upright, the forearm in steel armor rising from the bottom edge of the picture, fingers curled closed. Realistic painted video game sprite, smooth volumetric shading, warm light from above, deep shadows. Plain flat dark green background, empty.

## steel-back

Seed 3, options `--mirror --fist 266,142 --turn -22 --cover steel --light 1.0`.

> Medieval plate armor arm raised, clenched steel fist at the top, all fingers folded into the palm, articulated finger plates, polished iron, forearm vambrace going down out of the picture. Realistic painted video game sprite, smooth volumetric shading, warm light from above, deep shadows. Plain flat dark green background, empty.

## leather

Seed 3, options `--mirror --fist 276,183 --turn -36 --scale 0.145 --cover leather`.

> Clenched armored fist, power symbol, dark steel plate gauntlet with rivets, knuckle plates, vertical forearm in the middle of the picture. Realistic painted video game sprite, smooth volumetric shading, warm light from above, deep shadows. Plain flat dark green background, empty.

# The hero's feet

`tools/sprites/feet.py` makes the foot of a kick from three pictures of a
standing leg: it turns the toes up, bends the leg at the ankle, and gives the
bare foot every race's skin (`<race>[-f]-foot.hand`). `shoe.hand` is the low
part of `boot.hand`. The middle of these pictures is the ankle.

## foot-bare

Seed 3.

> One man's bare right foot and lower leg standing upright, side view, toes pointing left, five toes, ankle bone, muscular calf going up out of the picture. Natural tan skin, anatomically correct. Realistic painted video game sprite for a 1990s first-person fantasy game, smooth volumetric shading, warm light from above, deep shadows. Plain flat solid green background (#00FF00), completely empty. No text, no border, no second leg.

## foot-boot

Seed 11.

> One old brown leather knight's boot in side view, kicking to the left: thick sole facing left, toe pointing up, heel down, tall boot shaft with straps and buckles going right to the edge of the picture. Realistic painted video game sprite for a 1990s first-person fantasy game, smooth volumetric shading, warm light from above, deep shadows. Plain flat solid green background (#00FF00), completely empty. No text, no border, no second leg.

## foot-steel

Seed 11.

> One medieval steel sabaton and greave, armored foot and shin in side view, standing upright, toe pointing left, articulated foot plates, polished iron, shin plate going up out of the picture. Realistic painted video game sprite for a 1990s first-person fantasy game, smooth volumetric shading, warm light from above, deep shadows. Plain flat solid green background (#00FF00), completely empty. No text, no border, no second leg.
