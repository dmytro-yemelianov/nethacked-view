"""What each weapon looks like, for the prompts, and how its picture is turned.

The keys are the objects' own names; an unidentified look ("runed dagger") is
the same object and takes the same picture. The model draws a weapon upright;
the hand holds it by its lower left end, as C's tiles have it, so a picture is
turned by `TURN` degrees clockwise unless `TURNS` says otherwise.
"""

TURN = 45
# Drawn upside down by the model, or no long thing at all.
# These pictures are made of others with `retouch.py`: the bows of the orcish
# bow (bow 1.35 1.05 0.7, elven bow 0.95 1.5 1.0, yumi 1.5 0.5 0.45), the elven
# short sword of the elven broadsword (0.72 1.05 1.12); the orcish dagger is a
# second drawing of the orcish short sword. The boomerang, the rubber hose and
# the crossbow are washed.
TURNS = {
    "shuriken": 0,
    "boomerang": 0,
    "bullwhip": 0,
    "sling": 0,
    # drawn with the point down
    "athame": 225,
    "rubber hose": 0,
    "crossbow": 0,
    "bow": 0,
    "elven bow": 0,
    "orcish bow": 0,
    "yumi": 0,
}

ARROW = "One archery arrow standing upright: small pointed {head} arrowhead at the very top, straight {shaft}, three big {fletch} feathers at the bottom end"
SPEAR = "One short thick spear standing upright, {head} spearhead at the top, {shaft}"
DAGGER = "One dagger standing upright, {blade} pointing up, {hilt} at the bottom"
SWORD = "One {kind} standing upright, {blade} pointing up, {hilt} at the bottom"
POLE = "One polearm standing upright, thick brown wooden shaft, at the top a very large steel head: {head}"
MACE = "One {kind} standing upright, {head} at the top, {shaft}"
BOW = "One {kind} standing upright, seen from the side, wide D shape, very thick chunky {limbs}, taut straight pale string, bright warm light"

WEAPONS = {
    "arrow": ARROW.format(head="iron", shaft="brown wooden shaft", fletch="white and blue"),
    "elven arrow": ARROW.format(head="slender leaf-shaped", shaft="pale carved wooden shaft with runes", fletch="green"),
    "orcish arrow": ARROW.format(head="crude jagged black iron", shaft="rough dark wooden shaft", fletch="ragged dark red"),
    "silver arrow": ARROW.format(head="shining silver", shaft="polished silver shaft", fletch="white"),
    "ya": ARROW.format(head="narrow steel", shaft="yellow bamboo shaft with joints", fletch="black and white"),
    "crossbow bolt": "One short arrow standing upright, thick wooden shaft, sharp square steel arrowhead at the top, two stiff brown feathers at the bottom",
    "dart": "One heavy throwing dart standing upright, iron spike at the top, red wooden body, blue feathers at the bottom",
    "shuriken": "One steel four-pointed throwing star, flat, seen from the front, a round hole in the middle, sharp dark edges",
    "boomerang": "One curved wooden boomerang, V shape, painted with yellow and red bands",
    "spear": SPEAR.format(head="iron leaf-shaped", shaft="brown wooden shaft bound with leather"),
    "elven spear": SPEAR.format(head="long slender pale", shaft="carved pale wooden shaft with green ribbon and runes"),
    "orcish spear": SPEAR.format(head="crude jagged black iron", shaft="rough dark wooden shaft bound with dirty rope"),
    "dwarvish spear": SPEAR.format(head="broad heavy steel", shaft="stout short oak shaft with iron bands"),
    "silver spear": SPEAR.format(head="shining silver", shaft="grey steel shaft with silver bands"),
    "javelin": SPEAR.format(head="small narrow iron", shaft="slim light wooden shaft with a cord grip"),
    "trident": "One trident standing upright, three barbed steel prongs at the top, thick brown wooden shaft",
    "dagger": DAGGER.format(blade="broad double-edged steel blade", hilt="brown leather grip with an iron crossguard"),
    "elven dagger": DAGGER.format(blade="slender leaf-shaped pale blade with runes", hilt="green wrapped grip with a curved guard"),
    "orcish dagger": SWORD.format(kind="crude dagger", blade="short jagged dark iron blade", hilt="grey rag-wrapped grip with a small iron crossguard and round pommel"),
    "silver dagger": DAGGER.format(blade="shining silver blade", hilt="dark blue grip with a silver crossguard"),
    "athame": DAGGER.format(blade="long black-handled ritual knife blade engraved with occult signs", hilt="black grip with a crescent guard"),
    "scalpel": "One surgeon's scalpel standing upright, small sharp steel blade at the top, long thin ridged steel handle at the bottom",
    "knife": "One plain kitchen knife standing upright, single-edged steel blade pointing up, simple brown wooden handle at the bottom, no guard",
    "stiletto": SWORD.format(kind="slender dagger", blade="very narrow straight steel blade", hilt="black leather grip with a small steel crossguard and round pommel"),
    "worm tooth": "One huge curved ivory fang standing upright, sharp point at the top, broken yellowed root at the bottom",
    "crysknife": DAGGER.format(blade="milky white curved blade carved from a giant tooth", hilt="grip wrapped in blue cord"),
    "axe": "One hand axe standing upright, single broad steel blade at the top, brown wooden handle",
    "battle-axe": "One great battle axe standing upright, two large crescent steel blades at the top, long thick wooden handle",
    "short sword": SWORD.format(kind="knight's arming sword", blade="wide straight double-edged steel blade", hilt="brown leather grip with an iron crossguard and round iron pommel"),
    "elven short sword": SWORD.format(kind="knight's sword", blade="slim leaf-shaped pale blue blade", hilt="green leather grip with a curved golden crossguard and round golden pommel"),
    "orcish short sword": SWORD.format(kind="crude sword", blade="jagged dark rusty iron blade", hilt="grey rag-wrapped grip with a rough iron crossguard and round pommel"),
    "dwarvish short sword": SWORD.format(kind="heavy sword", blade="very wide straight steel blade", hilt="oak wood grip with a square bronze crossguard and round bronze pommel"),
    "scimitar": SWORD.format(kind="scimitar", blade="broad curved steel blade", hilt="brown grip with a brass guard"),
    "silver saber": SWORD.format(kind="cavalry saber", blade="slim curved shining silver blade", hilt="black grip with a silver knuckle guard"),
    "broadsword": SWORD.format(kind="knight's broadsword", blade="wide long double-edged steel blade", hilt="black leather grip with a heavy iron crossguard and round iron pommel"),
    "elven broadsword": SWORD.format(kind="broadsword", blade="wide leaf-shaped pale blade with runes", hilt="green grip with a curved golden guard"),
    "long sword": SWORD.format(kind="knight's long sword", blade="long straight double-edged steel blade", hilt="red leather grip with a brass crossguard and round pommel"),
    "two-handed sword": SWORD.format(kind="huge two-handed sword", blade="enormous long wide steel blade", hilt="long dark leather grip with a wide crossguard"),
    # Said shorter, it is drawn half in its sheath.
    "katana": "One bare katana sword without its sheath, standing upright, the whole long slightly curved blade is bright polished steel up to the tip, a small round brass guard, short grip wrapped in dark blue cord at the bottom.",
    "tsurugi": SWORD.format(kind="ancient Japanese great sword", blade="very long straight double-edged steel blade", hilt="long grip wrapped in white and red cord with a round golden guard"),
    "runesword": SWORD.format(kind="black sword", blade="long wide black iron blade with glowing blue runes", hilt="black grip with a winged guard"),
    "partisan": POLE.format(head="a broad triangular blade with two small side wings"),
    "ranseur": POLE.format(head="a long central spike with two upturned crescent side prongs"),
    "spetum": POLE.format(head="a long spike with two backswept side blades, like a fork"),
    "glaive": POLE.format(head="one long single-edged curved knife blade"),
    "halberd": POLE.format(head="an axe blade on one side, a hook on the other and a spike on top"),
    "bardiche": POLE.format(head="one very tall crescent axe blade"),
    "voulge": POLE.format(head="one heavy cleaver blade"),
    "fauchard": POLE.format(head="one curved sickle blade"),
    "guisarme": POLE.format(head="a blade with a long hook curving back"),
    "bill-guisarme": POLE.format(head="a hooked bill blade with a spike on top and a spur behind"),
    "lucern hammer": POLE.format(head="a four-pronged hammer with a long spike on top"),
    "bec de corbin": POLE.format(head="a hammer with a long curved beak behind it, like a crow's"),
    "dwarvish mattock": "One heavy mattock standing upright, huge iron pick and adze head across the top, thick oak handle",
    "lance": "One jousting lance standing upright, long tapering grey steel cone, sharp point at the top, round flared handguard and grip at the bottom",
    "mace": MACE.format(kind="medieval flanged mace, not a hammer", head="round pear-shaped iron head made of six vertical flanges", shaft="thick iron shaft with a brown leather grip"),
    "silver mace": MACE.format(kind="medieval flanged mace, not a hammer", head="round pear-shaped shining silver head made of six vertical flanges", shaft="silver shaft with a dark blue grip"),
    "morning star": MACE.format(kind="morning star", head="round iron ball covered in long spikes", shaft="thick brown wooden shaft"),
    "war hammer": MACE.format(kind="war hammer", head="big square steel hammer head with a spike behind", shaft="thick brown wooden handle"),
    "club": MACE.format(kind="wooden club", head="thick knotted heavy end", shaft="narrower rough grip at the bottom"),
    "rubber hose": "One piece of green rubber hose bent in an S shape",
    "quarterstaff": "One thick straight wooden quarterstaff standing upright, iron caps at both ends, leather binding in the middle",
    "aklys": MACE.format(kind="short club", head="thick studded wooden end", shaft="narrow grip with a long leather thong tied at the bottom"),
    "flail": "One flail standing upright, thick brown wooden handle at the bottom, short iron chain and a spiked iron ball at the top",
    "bullwhip": "One coiled brown leather bullwhip with a braided handle",
    "bow": BOW.format(kind="hunting bow", limbs="light honey-colored wooden limbs with a red leather grip"),
    "elven bow": BOW.format(kind="elven bow", limbs="graceful recurved pale limbs carved with green leaves and runes"),
    "orcish bow": BOW.format(kind="crude bow", limbs="rough grey-brown wooden limbs bound with white bone and yellow rope"),
    "yumi": BOW.format(kind="very tall Japanese longbow", limbs="asymmetric bright red lacquered limbs with white binding"),
    "sling": "One shepherd's sling, a wide brown leather pouch cradling a round grey stone, hanging from two long braided cords that meet at the top",
    "crossbow": "One crossbow seen from above, brown wooden stock pointing up, steel bow across the top, taut string",
}


def weapon_subject(name):
    return WEAPONS[name]


def turn_for(name):
    return TURNS.get(name, TURN)
