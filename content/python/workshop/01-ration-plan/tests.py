def test_an_exact_split_leaves_nothing():
    assert ration_plan(12, 4) == (3, 0)


def test_the_rest_is_left_over():
    assert ration_plan(17, 5) == (3, 2)


def test_not_enough_for_one_day():
    assert ration_plan(3, 8) == (0, 3)


def test_an_empty_cart():
    assert ration_plan(0, 6) == (0, 0)


def test_no_travelers():
    assert ration_plan(9, 0) == (0, 9)
