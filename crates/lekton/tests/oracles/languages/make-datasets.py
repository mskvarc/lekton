"""Prints the datasets of tests/suites/canonical-hashes/datasets.nq, each after a line with `# ` and its name.

    python3 tests/oracles/languages/make-datasets.py                  # every dataset
    python3 tests/oracles/languages/make-datasets.py <hashes>...      # those that at least two files have one hash for, with it before the name

A file of hashes has one line for each dataset, in their order. The same datasets come out every time. Each family needs another part of RDFC-1.0, and most have blank nodes that only the
hashes of section 4.8 tell apart."""

import random
import sys
from collections import Counter

P, Q = "<http://e.x/p>", "<http://e.x/q>"


def cycle(count, start=0):
    return [(start + node, P, start + (node + 1) % count) for node in range(count)]


def both_ways(edges):
    return [(one, P, two) for one, two in edges] + [(two, P, one) for one, two in edges]


def grid(width, height, is_torus):
    edges = []
    for row in range(height):
        for column in range(width):
            node = row * width + column
            if is_torus or column + 1 < width:
                edges.append((node, P, row * width + (column + 1) % width))
            if is_torus or row + 1 < height:
                edges.append((node, Q, (row + 1) % height * width + column))
    return edges


def petersen(count, step):
    outer = [(node, (node + 1) % count) for node in range(count)]
    inner = [(count + node, count + (node + step) % count) for node in range(count)]
    return both_ways(outer + inner + [(node, count + node) for node in range(count)])


def tree(source, count):
    return [(source.randrange(max(1, node // 2)), P, node) for node in range(1, count)]


def shapes(source):
    """Statements with few symmetries less than a random graph has, by name."""
    for count in range(1, 16):
        yield f"cycle-{count}", cycle(count)
    for one, two in [(2, 3), (3, 3), (4, 2), (5, 5), (6, 3), (4, 8), (12, 3), (11, 11)]:
        yield f"cycles-{one}-{two}", cycle(one) + cycle(two, one)
    for count in range(2, 6):
        nodes = range(count)
        yield f"complete-{count}", [(one, P, two) for one in nodes for two in nodes if one != two]
        yield f"complete-with-loops-{count}", [(one, P, two) for one in nodes for two in nodes]
        yield f"one-way-{count}", [(one, P, two) for one in nodes for two in nodes if one < two]
    for one, two in [(1, 3), (2, 2), (2, 3), (3, 3), (1, 6)]:
        yield f"bipartite-{one}-{two}", both_ways([(left, one + right) for left in range(one) for right in range(two)])
    for width, height in [(2, 2), (3, 2), (3, 3), (4, 3), (4, 4), (5, 2)]:
        yield f"grid-{width}-{height}", grid(width, height, False)
        yield f"torus-{width}-{height}", grid(width, height, True)
    for count, step in [(3, 1), (4, 1), (5, 1), (5, 2), (6, 1), (7, 2)]:
        yield f"petersen-{count}-{step}", petersen(count, step)
    for count in range(2, 26):
        yield f"tree-{count}", tree(source, count)
        yield f"path-{count}", [(node, P, node + 1) for node in range(count - 1)]
    for count in range(1, 16):
        yield f"list-{count}", [(node, P, f'"{node % 3}"') for node in range(count)] + [(node, Q, node + 1) for node in range(count - 1)]
    for count in range(1, 12):
        yield f"alike-{count}", [(node, P, '"o"') for node in range(count)]


def random_graph(source, nodes, statements, has_ground):
    terms = list(range(nodes)) * 2 + (["<http://e.x/a>", "<http://e.x/b>"] if has_ground else [])
    objects = terms + (['"1"', '"1"@en', '"1"^^<http://e.x/d>', '"\\t\\u00E9\\\\"'] if has_ground else [])
    return [(source.choice(terms), source.choice([P, P, P, Q]), source.choice(objects)) for _ in range(statements)]


def written(source, statements, graphs):
    """The lines of the statements in random order, with random labels, each in one of the graphs."""
    used = {term for statement in statements for term in statement if isinstance(term, int)}
    used.update(graph for graph in graphs if isinstance(graph, int))
    labels = source.sample(range(100, 1000), len(used))
    names = {node: f"_:n{label}" for node, label in zip(sorted(used), labels)}
    lines = set()
    for statement in statements:
        terms = [names.get(term, term) for term in statement]
        graph = source.choice(graphs)
        lines.add(" ".join(terms + ([names.get(graph, graph)] if graph != "" else []) + ["."]))
    lines = sorted(lines)
    source.shuffle(lines)
    return "".join(line + "\n" for line in lines)


def main():
    source = random.Random(20261228)
    datasets = [(name, statements, [""]) for name, statements in shapes(source)]
    for name, statements in shapes(source):
        if len(statements) <= 24:
            datasets.append((f"{name}-in-a-graph", statements, ["<http://e.x/g>"]))
    for number in range(700):
        nodes = source.randint(2, 6) if number % 2 else source.randint(7, 16)
        count = source.randint(nodes // 2 + 1, 2 * nodes)
        datasets.append((f"random-{number}", random_graph(source, nodes, count, number % 3 == 0), [""]))
    for number in range(300):
        nodes = source.randint(2, 8)
        graphs = [["", "<http://e.x/g>"], ["", nodes], [nodes, nodes + 1], ["", "<http://e.x/g>", 0]][number % 4]
        datasets.append((f"random-graphs-{number}", random_graph(source, nodes, source.randint(1, 2 * nodes), number % 3 == 0), graphs))
    answers = []
    for path in sys.argv[1:]:
        with open(path, encoding="ascii") as file:
            answers.append(file.read().split())
        assert len(answers[-1]) == len(datasets), f"{path} is for other datasets"
    for number, (name, statements, graphs) in enumerate(datasets):
        text = written(source, statements, graphs)
        if answers:
            [(answer, count)] = Counter(answer[number] for answer in answers if answer[number] != "-").most_common(1) or [("-", 0)]
            if count < 2:
                continue
            name = f"{answer} {name}"
        print(f"# {name}")
        print(text, end="")


main()
