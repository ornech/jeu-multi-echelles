"""Reader of SPICE text kernels: assignments found in the data blocks only."""

import re

from astro_error import AstroError

_ASSIGNMENT = re.compile(r"([A-Za-z0-9_\-]+)\s*(\+?=)\s*(\([^)]*\)|'[^']*'|[^\s()]+)")


def parse(text):
    """Maps each variable name to its list of raw tokens; a later `=` overrides."""
    data, inside = [], False
    for line in text.split("\n"):
        marker = line.strip()
        if marker == "\\begindata":
            inside = True
        elif marker == "\\begintext":
            inside = False
        elif inside:
            data.append(line)
    variables = {}
    for name, operator, value in _ASSIGNMENT.findall("\n".join(data)):
        tokens = [t for t in re.split(r"[\s,]+", value.strip("()")) if t]
        if operator == "+=":
            variables.setdefault(name, []).extend(tokens)
        else:
            variables[name] = tokens
    return variables


def numbers(variables, name):
    """Numeric values of a variable, or None when the kernel does not define it."""
    if name not in variables:
        return None
    try:
        return [float(token.replace("D", "E").replace("d", "e")) for token in variables[name]]
    except ValueError as error:
        raise AstroError(f"text kernel: {name} is not numeric") from error
