def test_a_new_skin_is_empty():
    skin = WaterSkin(10)
    assert skin.capacity == 10
    assert skin.level == 0


def test_fill_stops_at_the_capacity():
    skin = WaterSkin(10)
    assert skin.fill(7) == 7
    assert skin.fill(7) == 3
    assert skin.level == 10


def test_drink_stops_at_zero():
    skin = WaterSkin(10)
    skin.fill(4)
    assert skin.drink(1) == 1
    assert skin.drink(9) == 3
    assert skin.level == 0


def test_each_skin_keeps_its_own_level():
    first = WaterSkin(5)
    second = WaterSkin(5)
    first.fill(2)
    assert second.level == 0


def test_equal_capacity_and_level_are_equal():
    first = WaterSkin(8)
    second = WaterSkin(8)
    first.fill(3)
    second.fill(3)
    assert first == second


def test_different_skins_are_not_equal():
    full = WaterSkin(8)
    full.fill(8)
    assert not (full == WaterSkin(8))
    assert not (WaterSkin(8) == WaterSkin(9))


def test_a_skin_is_not_a_number():
    assert not (WaterSkin(8) == 8)
