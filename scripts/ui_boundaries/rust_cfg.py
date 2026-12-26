"""feature と test の論理式を評価し、OS 固有の条件は両方の可能性を残す。"""
import re


def args(body):
    depth = 0
    start = 0
    for i, ch in enumerate(body):
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        elif ch == "," and depth == 0:
            yield body[start:i].strip()
            start = i + 1
    if body[start:].strip():
        yield body[start:].strip()


def possible(predicate, features, test):
    if predicate == "test":
        return {test}
    feature = re.fullmatch(r'feature\s*=\s*"([^"]+)"', predicate)
    if feature:
        return {feature[1] in features}
    expr = re.fullmatch(r"(any|all|not)\s*\((.*)\)", predicate, re.S)
    if not expr:
        return {True, False}
    values = [possible(term, features, test) for term in args(expr[2])]
    if expr[1] == "not":
        return {not value for value in values[0]}
    if expr[1] == "any":
        return {any(True in v for v in values), any(v == {True} for v in values)}
    return {all(True in v for v in values), all(v == {True} for v in values)}


def active(attrs, features, test):
    output = []
    for attr in re.findall(r"#\s*\[([^\]]+)\]", attrs, re.S):
        condition = re.fullmatch(r"cfg(_attr)?\s*\((.*)\)", attr.strip(), re.S)
        if not condition:
            output.append(attr)
            continue
        if not condition[1]:
            if True not in possible(condition[2].strip(), features, test):
                return None
            continue
        term, *rest = args(condition[2])
        if possible(term, features, test) == {True}:
            nested = active("".join(f"#[{x}]" for x in rest), features, test)
            if nested is None:
                return None
            output.append(nested)
    return "\n".join(output)


def classify(attrs, features):
    if active(attrs, features, False) is not None:
        return False, "ok"
    return True, "skip" if active(attrs, features, True) is None else "ok"
