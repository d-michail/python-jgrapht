"""
Community detection
===================

Split a social network into communities with label propagation, greedy modularity, Louvain,
Leiden and overlapping clustering.
"""

import matplotlib.pyplot as plt

import jgrapht as jg
from jgrapht import drawing

g = jg.named_graph("zachary_karate_club")

# %%
# Label propagation is fast and random; a seed makes it repeatable. The result is a list of
# communities, each a list of vertices.

communities = jg.label_propagation_clustering(g, seed=5)
print(len(communities), "communities of sizes", sorted(len(c) for c in communities))

# %%
# Draw the graph with one color per community.

palette = ["tomato", "mediumseagreen", "royalblue", "gold", "orchid", "darkorange"]
color = {v: palette[i % len(palette)] for i, community in enumerate(communities) for v in community}
pos = jg.fruchterman_reingold_layout(g, seed=3)
drawing.draw(g, pos, vertex_color=color, vertex_size=250, font_size=8)
plt.show()

# %%
# Another method, greedy modularity maximization, usually finds communities of a better quality.

print([sorted(c) for c in jg.greedy_modularity_clustering(g)][:2])

# %%
# The Louvain and Leiden methods also maximize modularity and scale to large graphs. Leiden refines
# the communities on the way, to keep them connected. A larger resolution gives smaller ones.

for name, method in [("Louvain", jg.louvain_clustering), ("Leiden", jg.leiden_clustering)]:
    clusters = method(g, seed=5)
    print(name, len(clusters), "communities, modularity", round(jg.modularity(g, clusters), 3))
print(len(jg.leiden_clustering(g, resolution=2.0, seed=5)), "communities at resolution 2")

# %%
# Communities can also overlap. Overlapping clustering merges the friendship groups found around
# every vertex, so a vertex may belong to several communities.

overlapping = jg.overlapping_clustering(g)
print(len(overlapping), "communities of sizes", sorted(len(c) for c in overlapping))
counts = {}
for community in overlapping:
    for v in community:
        counts[v] = counts.get(v, 0) + 1
print("in several communities:", sorted(v for v, n in counts.items() if n > 1))
