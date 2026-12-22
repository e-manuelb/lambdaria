def test_adds_the_prices():
    assert total([1500, 2500]) == 4000


def test_an_empty_list_costs_nothing():
    assert total([]) == 0
