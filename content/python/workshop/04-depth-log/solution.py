class BadLine(Exception):
    def __init__(self, number):
        super().__init__(number)
        self.number = number


def read_depths(lines):
    depths = []
    for number, line in enumerate(lines, start=1):
        if not line.strip():
            continue
        try:
            depths.append(int(line))
        except ValueError as error:
            raise BadLine(number) from error
    return depths
