class WaterSkin:
    def __init__(self, capacity):
        self.capacity = capacity
        self.level = 0

    def fill(self, amount):
        poured = min(amount, self.capacity - self.level)
        self.level += poured
        return poured

    def drink(self, amount):
        taken = min(amount, self.level)
        self.level -= taken
        return taken

    def __eq__(self, other):
        if not isinstance(other, WaterSkin):
            return NotImplemented
        return (self.capacity, self.level) == (other.capacity, other.level)
