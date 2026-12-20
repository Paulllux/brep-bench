"""A drafted block shrunk by a half. The block on the rectangle from (-20, -15, 0) to (20, 15, 0),
20 tall, its four sides drafted 3° in toward its middle as they rise, shrunk by 1/2: every point at
least 1/2 inside it."""
from offset import offset
from polytope import frustum


def build():
    return offset(frustum(20, 15, 20, 3), -0.5)
