.. _algorithms/matching:

Matching
********

.. currentmodule:: jgrapht

Maximum cardinality and maximum weight matchings in general and bipartite graphs, perfect
matchings and greedy approximations. Matchings are returned as :class:`Matching` objects with their
edges and weight, the sum of the matched edge weights.

The weighted matchings of the Blossom V algorithm can be computed exactly with integer weights of any
size, and with a dual solution that proves that they are optimal.

Example
=======

.. code-block:: pycon

  >>> import jgrapht as jg
  >>> g = jg.ring_graph(6)
  >>> m = jg.maximum_matching(g)
  >>> len(m.edges), m.weight
  (3, 3.0)
  >>> jg.perfect_matching(g).weight
  3.0
  >>> big = 10**30
  >>> weights = {0: big, 1: big + 1, 2: big, 3: big + 1, 4: big, 5: big + 1}
  >>> m = jg.perfect_matching(g, weights=weights, dual=True)
  >>> m.weight == 3 * big
  True
  >>> sum(m.dual.vertices.values()) + sum(m.dual.blossoms.values()) == m.weight
  True

Functions
=========

.. autofunction:: maximum_matching
.. autofunction:: weighted_matching
.. autofunction:: perfect_matching
.. autofunction:: bipartite_maximum_matching
.. autofunction:: bipartite_maximum_weight_matching
.. autofunction:: bipartite_minimum_weight_perfect_matching
.. autoclass:: Matching
   :members:
.. autoclass:: MatchingDual
   :members:
