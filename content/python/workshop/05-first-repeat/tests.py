def test_the_earliest_second_appearance_wins():
    assert first_repeat([5, 8, 8, 5]) == 8


def test_a_repeat_far_apart():
    assert first_repeat([3, 1, 4, 3]) == 3


def test_zero_can_repeat():
    assert first_repeat([0, 2, 0]) == 0


def test_no_repeat():
    assert first_repeat([2, 4, 6]) is None
    assert first_repeat([]) is None


def test_a_long_list():
    seals = list(range(100_000))
    seals.append(99_999)
    assert first_repeat(seals) == 99_999
