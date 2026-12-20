"""A tapered block shrunk until its top closes to a ridge. The block on the rectangle from
(-12, -8, 0) to (12, 8, 0), 20 tall, its four sides leaning 15° in toward its middle as they rise,
shrunk by 4: every point at least 4 inside it."""
from offset import offset
from polytope import frustum


def build():
    return offset(frustum(12, 8, 20, 15), -4)
