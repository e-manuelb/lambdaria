def test_reads_the_depths_in_order():
    assert read_depths(["12", " 7 ", "-3"]) == [12, 7, -3]


def test_blank_lines_are_skipped():
    assert read_depths(["4", "", "   ", "9"]) == [4, 9]


def test_an_empty_log():
    assert read_depths([]) == []


def test_a_bad_line_reports_its_position():
    try:
        read_depths(["4", "", "deep", "9"])
    except BadLine as error:
        assert error.number == 3
        assert isinstance(error.__cause__, ValueError)
    else:
        assert False, "BadLine was not raised"


def test_a_decimal_is_a_bad_line():
    try:
        read_depths(["2.5"])
    except BadLine as error:
        assert error.number == 1
    else:
        assert False, "BadLine was not raised"
