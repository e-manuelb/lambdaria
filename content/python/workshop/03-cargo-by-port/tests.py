def test_crates_are_grouped_in_arrival_order():
    arrivals = [("north", "salt"), ("south", "rope"), ("north", "amber")]
    assert cargo_by_port(arrivals) == {"north": ["salt", "amber"], "south": ["rope"]}


def test_a_repeated_crate_is_listed_twice():
    arrivals = [("east", "tea"), ("east", "tea")]
    assert cargo_by_port(arrivals) == {"east": ["tea", "tea"]}


def test_no_arrivals():
    assert cargo_by_port([]) == {}


def test_the_list_is_not_changed():
    arrivals = [("west", "wool"), ("east", "ink")]
    cargo_by_port(arrivals)
    assert arrivals == [("west", "wool"), ("east", "ink")]
