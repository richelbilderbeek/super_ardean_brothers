"""Compose the songs that loop: the song of the menu and the songs of the levels.

Like the art of Vanizla, every song is a frieze: a pattern that almost repeats.
A song is a progression of four chords, played four times.
Under every chord, a plucked string repeats the same pattern,
of which one note changes every time the chords start again.
Soft pads hold the chords and a round bass plays their roots.
From the second time onwards, a soft melody joins in, with long notes
that never go higher than the A above the middle C.

The kind of a level sets the mood:

- above the ground: calm and bright, in Lydian
- under the ground: slow and dark, in Aeolian, without drums
- treetops: light and airy, in the major pentatonic
- city: a bit busier, in Dorian, with a soft beat
- bridge: steady, in Mixolydian
- water: very slow and wavy, in Aeolian, without drums
- menu: patient and warm, in Dorian
"""

import random

SCALES = {
    "lydian": [0, 2, 4, 6, 7, 9, 11],
    "aeolian": [0, 2, 3, 5, 7, 8, 10],
    "pentatonic": [0, 2, 4, 7, 9],
    "dorian": [0, 2, 3, 5, 7, 9, 10],
    "mixolydian": [0, 2, 4, 5, 7, 9, 10],
}

# Per kind: scale, slowest and fastest tempo, drums ('none', 'heartbeat' or 'soft beat'),
# and the chord progressions to choose from, as degrees of the scale
KINDS = {
    "overground": ("lydian", 80, 90, "heartbeat", [[0, 1, 4, 0], [0, 4, 1, 3], [0, 5, 1, 4]]),
    "underground": ("aeolian", 62, 70, "none", [[0, 5, 3, 4], [0, 3, 5, 6], [0, 6, 5, 3]]),
    "treetops": ("pentatonic", 84, 94, "heartbeat", [[0, 3, 1, 2], [0, 2, 3, 1], [0, 4, 3, 2]]),
    "city": ("dorian", 92, 100, "soft beat", [[0, 3, 0, 4], [0, 6, 3, 4], [0, 1, 3, 0]]),
    "bridge": ("mixolydian", 84, 92, "heartbeat", [[0, 6, 3, 0], [0, 3, 6, 4], [0, 4, 6, 3]]),
    "water": ("aeolian", 56, 62, "none", [[0, 5, 0, 3], [0, 3, 5, 4], [0, 2, 5, 6]]),
    "menu": ("dorian", 74, 74, "heartbeat", [[0, 6, 3, 4]]),
}

# Patterns of the plucked string, per eighth note: which note of the chord to play
PATTERNS = [
    [0, 1, 2, 3, 2, 1, 2, 1],
    [0, 2, 1, 2, 3, 2, 1, 2],
    [0, 1, 2, 1, 3, 1, 2, 1],
    [0, 2, 3, 2, 1, 2, 3, 2],
]

# Rhythms of the melody in one bar, in eighth notes, where None is a rest
MELODY_RHYTHMS = [
    [4, 4],
    [6, 2],
    [2, 6],
    [3, 3, 2],
    [8],
    [None, 4, 2],
]

HIGHEST_NOTE = 69  # A4, the A above the middle C, at 440 Hz


def scale_note(root, scale, degree):
    """The MIDI note of a degree of a scale, where degrees may go below 0 or above the scale"""
    octave, step = divmod(degree, len(scale))
    return root + 12 * octave + scale[step]


def chord_notes(root, scale, degree):
    """The notes of a chord on a degree of a scale: its root, third, fifth and octave"""
    if len(scale) == 5:
        # In a pentatonic scale, every other note is still a pleasant chord
        return [scale_note(root, scale, degree + step) for step in (0, 2, 4, 5)]
    notes = [scale_note(root, scale, degree + step) for step in (0, 2, 4, 7)]
    # A diminished chord sounds tense: give it a perfect fifth instead
    if notes[2] - notes[0] == 6:
        notes[2] += 1
    return notes


def compose(seed, kind):
    """Compose a song: its tempo, and per bar its chord, pattern, melody and drums"""
    rng = random.Random(seed)
    scale_name, slowest, fastest, drums, progressions = KINDS[kind]
    scale = SCALES[scale_name]
    root = 45 + rng.randint(0, 7)  # Between A2 and E3
    tempo = rng.randint(slowest, fastest)
    progression = rng.choice(progressions)
    # For more variety, a song has two parts with different chords: A, A, B, A
    others = [other for other in progressions if other != progression]
    second_part = rng.choice(others) if others else progression[2:] + progression[:2]
    pattern = list(rng.choice(PATTERNS))
    melody_rhythms = [rng.choice(MELODY_RHYTHMS) for _ in progression]
    bars = []
    for cycle in range(4):
        if cycle > 0:
            # Like a Vanizlan frieze, the pattern changes a little bit every time
            pattern[rng.randint(1, 7)] = rng.randint(0, 3)
        part = second_part if cycle == 2 else progression
        for bar, degree in enumerate(part):
            chord = chord_notes(root, scale, degree)
            melody = []
            if cycle > 0:
                for eighths in melody_rhythms[bar]:
                    if eighths is None:
                        melody.append((None, 2))
                        continue
                    note = rng.choice(chord[:3]) + 12
                    while note > HIGHEST_NOTE:
                        note -= 12
                    melody.append((note, eighths))
            bars.append((chord, list(pattern), melody))
    return tempo, bars, drums


def render(seed, kind):
    """The samples of a song that loops without a gap"""
    # Only rendering needs numpy, so that composing, and its self-test, need nothing extra
    import numpy as np
    from synth import (SAMPLE_RATE, add, bass, brush, echo, lead, normalize, pad, pluck,
                       soft_kick)

    tempo, bars, drums = compose(seed, kind)
    eighth = 60.0 / tempo / 2
    eighth_length = int(eighth * SAMPLE_RATE)
    bar_length = 8 * eighth_length
    total = np.zeros(bar_length * len(bars))
    random_numbers = np.random.default_rng(seed)
    for number, (chord, pattern, melody) in enumerate(bars):
        start = number * bar_length
        add(total, 0.30 * pad(chord[:3], 8 * eighth * 1.3), start)
        for step in range(0, 8, 2):
            add(total, 0.45 * bass(chord[0] - 12, eighth * 1.9), start + step * eighth_length)
        for step, index in enumerate(pattern):
            add(total, 0.22 * pluck(chord[index] + 12, eighth * 3), start + step * eighth_length)
        position = start
        for note, eighths in melody:
            if note is not None:
                add(total, 0.20 * lead(note, eighths * eighth * 0.95), position)
            position += eighths * eighth_length
        for step in range(8):
            position = start + step * eighth_length
            if drums != "none" and step in (0, 3):
                add(total, 0.35 * soft_kick(), position)
            if drums == "soft beat" and step in (2, 6):
                add(total, 0.12 * brush(random_numbers), position)
    return normalize(echo(total, 3 * eighth, feedback=0.3))


def self_test():
    """Test that every song that is composed has two parts, with different chords"""
    for kind in KINDS:
        for seed in range(5):
            _, bars, _ = compose(seed, kind)
            length = len(bars) // 4
            chords = [tuple(chord) for chord, _, _ in bars]
            first, again, second, last = (chords[i * length:(i + 1) * length] for i in range(4))
            assert first == again == last, kind
            assert second != first, kind
    print("Self-test passed")


def self_test_chords():
    """Test that no chord of any song of the game is diminished: its fifth is never a tritone"""
    for kind in KINDS:
        for seed in [42, *range(1001, 1010)]:
            _, bars, _ = compose(seed, kind)
            for chord, _, _ in bars:
                assert (chord[2] - chord[0]) % 12 != 6, (kind, seed, chord)
    print("Self-test passed")


if __name__ == "__main__":
    import sys

    if "--self-test-chords" in sys.argv:
        self_test_chords()
    if "--self-test" in sys.argv:
        self_test()
