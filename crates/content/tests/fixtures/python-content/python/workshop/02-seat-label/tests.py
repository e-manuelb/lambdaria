def test_one_digit_seats_get_a_zero():
    assert label("B", 7) == "B-07", "a one-digit seat needs a leading zero"


def test_two_digit_seats_stay():
    assert label("C", 12) == "C-12"
