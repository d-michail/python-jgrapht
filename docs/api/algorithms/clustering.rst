.. _algorithms/clustering:

Clustering
**********

.. currentmodule:: jgrapht

Community detection and graph clustering (Leiden, Louvain, label propagation, greedy modularity,
Girvan-Newman,
k-spanning-tree clustering), overlapping communities, and the modularity measure. Clusterings are
lists of vertex lists. All but :func:`overlapping_clustering` are partitions; in an overlapping
clustering a vertex may belong to several clusters, or to none.

Example
=======

.. code-block:: pycon

  >>> import jgrapht as jg
  >>> g = jg.named_graph('zachary_karate_club')
  >>> clusters = jg.greedy_modularity_clustering(g)
  >>> len(clusters)
  3
  >>> round(jg.modularity(g, clusters), 3)
  0.381

Functions
=========

.. autofunction:: leiden_clustering
.. autofunction:: louvain_clustering
.. autofunction:: label_propagation_clustering
.. autofunction:: k_spanning_tree_clustering
.. autofunction:: girvan_newman_clustering
.. autofunction:: greedy_modularity_clustering
.. autofunction:: overlapping_clustering
.. autofunction:: modularity
