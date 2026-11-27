"""Refusal raised by the astronomical import."""


class AstroError(Exception):
    """An input is refused; the message names the file, body or parameter."""
