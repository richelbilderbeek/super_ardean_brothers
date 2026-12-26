"""The notes of the sounds of the enemies and neutral mobs: all of them are notes of one
scale, C major pentatonic, so that they sound well together. Used by create_music.py.

A sound is: its first note, its wave, the steps in semitones from that note, its duration,
how much it wobbles, and how far every step slides (0.5 is up a fifth, -0.5 an octave down).

Usage, to test the notes: python3 scripts/creature_notes.py --self-test
"""

import math
import sys

NOTE_NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
SCALE = {"C", "D", "E", "G", "A"}
# A wobble of 0.01 is about a sixth of a semitone, to each side
MOST_WOBBLE = 0.01


def frequency(note):
    """The frequency of a note such as 'A4' or 'G#5', in Hz"""
    name, octave = note[:-1], int(note[-1])
    midi = 12 * (octave + 1) + NOTE_NAMES.index(name)
    return 440.0 * 2 ** ((midi - 69) / 12)


ENEMY_SOUNDS = {
    "harmless_walker": ("A3", "square", [0, -5], 0.2, 0.0, 0.0),
    "forward_walker": ("C4", "square", [0, 7], 0.2, 0.0, 0.0),
    "horizontal_walker": ("D4", "saw", [0, -7, 0], 0.3, 0.0, 0.0),
    "upwards_walker": ("E4", "triangle", [0, 12], 0.2, 0.0, 0.3348),
    "plant_enemy": ("E4", "triangle", [0, 0, 0], 0.3, 0.0, 0.0),
    "balat_srar": ("G3", "triangle", [0, 5, 9, 5], 0.6, 0.008, 0.0),
    "mil_dwili": ("D3", "triangle", [0, -2, -5, -2], 0.8, 0.01, 0.0),
    "tahti_neml": ("G4", "square", [0, 2, 0, 2], 0.1, 0.0, 0.0),
    "aggressive_walker": ("A4", "square", [0], 0.12, 0.0, -0.5),
    "harmless_floater": ("C4", "triangle", [0, -3, -8], 0.35, 0.01, 0.0),
    "forward_floater": ("D4", "triangle", [0, 5, 0, -2], 0.35, 0.01, 0.0),
    "downward_floater": ("A3", "triangle", [0, -5, -9], 0.35, 0.01, 0.0),
    "upwards_floater": ("C4", "triangle", [0, 4, 9], 0.35, 0.01, 0.0),
    "aggressive_floater": ("A4", "square", [0, 3], 0.15, 0.01, 0.0),
    "harmless_bouncer": ("G3", "square", [0, 12, 0], 0.25, 0.0, 0.5),
    "forward_bouncer": ("C4", "square", [0, 7, 12], 0.25, 0.0, 0.5),
    "downward_bouncer": ("A3", "saw", [12, 7, 0], 0.25, 0.0, -0.5),
    "upwards_bouncer": ("C4", "saw", [0, 2, 7], 0.25, 0.0, 0.5),
    "aggressive_bouncer": ("D4", "square", [0, 12], 0.12, 0.0, 0.5),
    # A low hiss, from deep in its pit
    "bes_sallur": ("A2", "saw", [0, 3, 0, -2], 0.5, 0.01, 0.0),
}


# The soft sound of every kind of neutral mob.
# These are softer and calmer than the sounds of the enemies
MOB_SOUNDS = {
    # A mushroom that hums softly
    "bar_prala": ("D3", "triangle", [0, 0, 2, 0], 1.6, 0.01, 0.0),
    # A crop that rustles in the wind
    "jirri_basla": ("A4", "noise", [0, 0, 0, 0], 1.2, 0.0, 0.0),
    # The shrine of Dahl Radam: a slow chime
    "shrine": ("C4", "triangle", [0, 7, 12, 7], 2.0, 0.01, 0.0),
    # A Ra Nifid hoots
    "ra_nifid": ("D4", "triangle", [0, 5, 0, -2], 1.0, 0.01, 0.0),
    # An Ilma Kabosh bubbles on the water
    "ilma_kabosh": ("C5", "triangle", [0, 4, 0, 7], 0.6, 0.01, 0.0),
    # An nsana hums a tune while walking
    "nsana": ("C4", "triangle", [0, 2, 4, 2], 1.2, 0.0, 0.0),
    # A Zar Hyet: a tiny high squeak
    "zar_hyet": ("E5", "triangle", [0, 0], 0.4, 0.01, 0.0),
}


def self_test():
    """Test that every sound starts and ends each step on a note of the scale"""
    for name, (note, _, steps, _, wobble, slide) in {**ENEMY_SOUNDS, **MOB_SOUNDS}.items():
        assert wobble <= MOST_WOBBLE, name
        for step in steps:
            start = frequency(note) * 2 ** (step / 12)
            for freq in (start, start * (1 + slide)):
                semitones = 12 * math.log2(freq / frequency("C4"))
                assert abs(semitones - round(semitones)) < 0.05, (name, freq)
                assert NOTE_NAMES[round(semitones) % 12] in SCALE, (name, freq)
    print("Self-test passed")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
