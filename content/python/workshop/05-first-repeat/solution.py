def first_repeat(seals):
    seen = set()
    for seal in seals:
        if seal in seen:
            return seal
        seen.add(seal)
    return None
