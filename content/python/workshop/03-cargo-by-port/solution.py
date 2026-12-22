def cargo_by_port(arrivals):
    cargo = {}
    for port, crate in arrivals:
        cargo.setdefault(port, []).append(crate)
    return cargo
