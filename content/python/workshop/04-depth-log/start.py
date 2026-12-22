class BadLine(Exception):
    def __init__(self, number):
        super().__init__(number)
        self.number = number


def read_depths(lines):
    raise NotImplementedError
