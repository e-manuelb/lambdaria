def ration_plan(portions, travelers):
    if travelers == 0:
        return (0, portions)
    return (portions // travelers, portions % travelers)
