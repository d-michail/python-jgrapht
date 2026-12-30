# Changelog

## [2.3.0] - 2026-12-30

### Added
- `shortest_directed_cycle_through`: a directed cycle of minimum weight through a given vertex.
- `weights` option of `perfect_matching` and `weighted_matching` (with `algorithm="blossom"`): exact
  matchings with integer weights of any size. `Matching.weight` is then an `int`.
- `dual=True` option of the same functions: `Matching.dual` is a `MatchingDual`, values of the vertices
  and blossoms that prove that the matching is optimal. They are exact with integer `weights`.

### Changed
- Built on `jgrapht` and `jgrapht-io` 1.4.0.
- Exports that would lose data or write an invalid file raise `GraphError`: parallel edges in digraph6
  and CSV matrices, control characters in GraphML and GEXF, matrix identifiers with whitespace, DIMACS
  identifiers that are not integers, and JSON collections with the same name.
- Reading DIMACS raises `GraphError` for an edge weight that is not a number; it was ignored.
- Writing LEMON quotes identifiers with whitespace and those that start with `"`, `#` or `@`, also
  without `escape_strings=True`.

### Fixed
- Writing GEXF dropped the attribute `label` of a vertex and wrote its identifier instead.
- Writing DOT quotes attribute names that need it, such as `x y` and `node`, writes the
  `cluster_attributes` of a subgraph as such and not as a vertex, and writes parallel edges in
  subgraphs once.
- Reading DOT dropped the attributes of a repeated edge in a `strict` graph.
- Reading GEXF and GraphML ignored some default values of attributes, and GraphML empty `<data/>`
  elements.
- Some graphs with 2, 4, 8 or 16 vertices were read from sparse6 with an additional loop.
- Writing Visio quotes identifiers with commas, quotes or line breaks.

## [2.2.0] - 2026-12-23

### Added
- `vertex_id` option for writing GML, so that a file keeps its vertex identifiers. They must be
  integers.
- `string_syntax="entities"` option for reading GML files that follow the GML specification, with
  entities such as `&quot;` and literal backslashes. The default is still JGraphT's dialect.
- Syntax errors in GML, DOT and JSON documents give the line and column.

### Changed
- Built on `jgrapht` and `jgrapht-io` 1.2.1.
- Writing GML always escapes `"` and `\` in strings; `escape_strings=True` also escapes newlines and
  tabs.
- Reading GML decodes all backslash escapes: `\n` in a file is now a newline, also in files with
  literal backslashes written by earlier versions. `string_syntax="entities"` keeps backslashes.
- Writing GML raises `GraphError` for edge identifiers that are not integers, infinite or NaN numbers,
  and attribute names with characters other than letters, digits and underscores.
- Reading DOT: a value with a backslash directly before a quote (`"a\\"b"`), as earlier versions wrote
  it, is an error.
- GML, JSON and DOT documents nested more than 128 levels deep raise `GraphError`.
- Reading GEXF also stores the `label` and `type` of edges and the `pid` of vertices, and GraphML text
  keeps its leading and trailing whitespace.

### Fixed
- Text with quotes, backslashes, newlines, non-ASCII characters or `<&>` survives writing and reading
  in DOT, GEXF, GML, GraphML and JSON. Before, GML garbled non-ASCII text, GraphML dropped `&amp;` and
  CDATA sections, and GML and DOT wrote files that could not be read back.
- Deeply nested GML, JSON and DOT documents crashed the interpreter.
- GML numbers such as `1.5E3` and `+2` were rejected.
- DOT identifiers that are keywords, such as a vertex named `node`, are written in quotes.
- Truncated GraphML and GEXF documents were accepted.
- Writing GraphML silently dropped attributes named `label` or `weight`, and the values of all but one
  when the graph, its vertices and its edges had attributes with the same name.
- Writing GraphML with `vertex_labels=True` or `edge_labels=True` ignored the attribute `label` and
  wrote the vertex identifier or an empty label.
- The order of the attribute declarations in GraphML and GEXF changed from run to run.

## [2.1.0] - 2026-12-23

### Added
- `louvain_clustering` and `leiden_clustering`: communities of undirected graphs, weighted or not,
  with a `resolution` parameter and a `seed`. Leiden optimises modularity or the Constant Potts
  Model (`quality="cpm"`).

### Changed
- Built on `jgrapht` and `jgrapht-io` 1.1.0.

## [2.0.1] - 2026-12-12

### Added
- `overlapping_clustering`: overlapping communities by friendship group inference (Rees and
  Gallagher); a vertex may be in several clusters, and isolated vertices are in none.
- `egonet`: the subgraph of the vertices within a radius of a vertex, with or without it, keeping
  the edges, weights and attributes of the graph.
- `radius` option of `single_source_distances` and `single_source_paths` with `algorithm="bfs"`:
  only the vertices at most `radius` edges away.

### Changed
- Built on `jgrapht` and `jgrapht-io` 1.0.2. `greedy_modularity_clustering` and
  `label_propagation_clustering` no longer reproduce Java's hash iteration order: greedy
  modularity may list the same clusters in another order, and label propagation may pick
  different (equally random) labels for a given seed.
- `write_graph` / `graph_to_string` write GEXF 1.3.
- `Matching.weight` is the sum of the matched edge weights for every algorithm, including
  `maximum_matching` and `bipartite_maximum_matching`, which reported the number of edges; use
  `len(matching)` for the cardinality.
- CSV import rejects empty input in every format, not only the matrix format.

### Fixed
- `minimum_mean_cycle` (Howard) could loop forever or return a cycle not matching its weight.
- `k_shortest_paths` with Eppstein could miss paths.
- `is_biconnected` reported a disconnected graph with a single block as biconnected.

## [2.0.0] - 2026-11-01
Complete rewrite on top of the Rust crate
[`jgrapht`](https://crates.io/crates/jgrapht) ([source](https://github.com/d-michail/jgrapht-rs)). This is a breaking change from the 1.x
series, which wrapped the GraalVM-built `jgrapht-capi` shared library.

### Added
- Event-driven import: `read_events`, `parse_events`, `event_formats`.
- TSPLIB tours and distances: `read_tsplib_tour`, `parse_tsplib_tour`, `tsplib_geographic_distance`.
- Derived graphs, as independent copies: `copy_graph`, `induced_subgraph`, `edge_subgraph`, `graph_union`, `as_undirected`, `reverse_edges`, `as_weighted`, `as_unweighted`.
- `as_unmodifiable` and `UnmodifiableGraph`: a read-only wrapper that holds a reference to its graph, shows its current state, raises `GraphError` on every modification, and is accepted by the algorithms.
- Drawing with matplotlib (`jgrapht.drawing`: `draw`, `draw_vertices`, `draw_edges`, `draw_vertex_labels`, `draw_edge_labels`) and conversion to and from NetworkX and pydot (`jgrapht.convert`: `to_nx`, `from_nx`, `to_pydot`, `from_pydot`). These packages are optional: install `jgrapht[plot]`, `jgrapht[networkx]` or `jgrapht[pydot]`.
- Graph I/O: `read_graph`, `parse_graph`, `write_graph`, `graph_to_string`, `import_formats`,
  `export_formats` for CSV, DIMACS, DOT, GEXF, GML, graph6, GraphML, JSON and TSPLIB (import), and
  LEMON, matrix and Visio (export), with vertex/edge attributes.
- Generators (`generators` module): `empty_graph`, `path_graph`, `ring_graph`, `star_graph`, `wheel_graph`, `complete_graph`, `complete_bipartite_graph`, `grid_graph`, `hypercube_graph`, `generalized_petersen_graph`, `windmill_graph`, `graph_from_weight_matrix`, `bipartite_graph_from_weight_matrix`, `gnp_random_graph`, `gnm_random_graph`, `barabasi_albert_graph`, `barabasi_albert_forest`, `scale_free_graph`, `directed_scale_free_graph`, `watts_strogatz_graph`, `prufer_tree`, `random_regular_graph`, `planted_partition_graph`, `kleinberg_small_world_graph`, `linearized_chord_diagram_graph`, `gnm_random_bipartite_graph`, `gnp_random_bipartite_graph`, `named_graph_names`, `named_graph`, `maximum_flow_network`, `bipartite_matching_network`, `minimum_cost_flow_network`; all accept `sparse=True`.
- Attributes: `vertex_attrs`, `edge_attrs` and `graph_attrs` of `Graph` and `SparseGraph`, live dicts for the vertices, edges and the graph. Copies and derived graphs copy them, removing a vertex or edge removes them, importers fill them and exporters write them (replacing the `attributes=True` option of `read_graph`), and the NetworkX and pydot conversions carry them.
- `Graph`: mutable graph whose vertices and edges are arbitrary hashable objects.
- `SparseGraph`: immutable graph on integer vertices `0..n` and edges `0..m`.
- `GraphPath`, `GraphError`.
- Shortest paths: `shortest_path`, `single_source_distances` (Dijkstra, Bellman-Ford,
  Floyd-Warshall, Johnson), `all_pairs_distances`, `astar_shortest_path` (with a Python heuristic callback).
- `shortest_path` / `single_source_distances` also accept `bidirectional_dijkstra`,
  `delta_stepping` and `bfs`.
- `k_shortest_paths` (Yen, Eppstein), `k_disjoint_shortest_paths` (Suurballe, Bhandari),
  `all_directed_paths`, `count_dag_paths`.
- Metrics: `diameter`, `radius`, `eccentricities`, `graph_center`, `graph_periphery`,
  `graph_pseudo_periphery`, `girth`.
- Matching: `maximum_matching` (sparse/dense Edmonds, greedy), `weighted_matching` (path growing,
  greedy), `perfect_matching` (Blossom V, minimize or maximize), bipartite
  `bipartite_maximum_matching`, `bipartite_maximum_weight_matching` and
  `bipartite_minimum_weight_perfect_matching`; results are `Matching` objects.
- Cycles: `has_cycle`, `vertices_on_cycles`, `simple_cycles` (Johnson, Tarjan, Tiernan,
  Szwarcfiter-Lauer, Hawick-James), `cycle_basis` (Paton, fundamental), `is_eulerian`,
  `eulerian_cycle`, `chinese_postman`, `minimum_mean_cycle`, `is_chordal`,
  `perfect_elimination_order`, `chordal_hole`.
- Connectivity: `is_connected`, `is_weakly_connected`, `is_strongly_connected`, `is_biconnected`,
  `articulation_points`, `bridges`, `biconnected_components`, `block_cut_tree`, `condensation`,
  `edge_connectivity`, `vertex_connectivity`, `is_k_edge_connected`, `is_k_vertex_connected`.
- Cuts: `minimum_st_cut`, `stoer_wagner_minimum_cut`, `gomory_hu_tree`, `equivalent_flow_tree`,
  `minimum_odd_cut`; results are `MinimumCut` objects.
- `minimum_arborescence_tree`, `maximum_arborescence_tree`, `steiner_tree`,
  `steiner_tree_weight`, `greedy_multiplicative_spanner`.
- Properties: `is_forest`, `is_tree`, `has_self_loops`, `has_multiple_edges`, `is_simple`,
  `is_complete`, `is_triangle_free`, `is_cubic`, `is_split`.
- Tours: `traveling_salesman_tour` (nearest neighbor, insertion heuristics, greedy, 2-approx,
  Christofides, 2-opt, random, Held-Karp), `hamiltonian_cycle`, `hamiltonian_path`.
- Isomorphism (VF2 with optional vertex/edge predicates, AHU for trees): `is_isomorphic`,
  `isomorphisms`, `is_subgraph_isomorphic`, `subgraph_isomorphisms`, `tree_isomorphism`.
- Planarity: `is_planar`, `planar_embedding`, `kuratowski_subdivision`.
- `lowest_common_ancestors`; transformations `complement`, `line_graph`, `transitive_closure`,
  `transitive_reduction`.
- Flow: `minimum_cost_flow` returning `MinimumCostFlow`.
- Clustering: `label_propagation_clustering`, `k_spanning_tree_clustering`,
  `girvan_newman_clustering`, `greedy_modularity_clustering`, `modularity`.
- Similarity: `link_score`, `predict_links`, `simrank`, `tree_edit_distance`.
- Layouts: `circular_layout`, `random_layout`, `fruchterman_reingold_layout`.
- `k_center`, `densest_subgraph`, `is_perfect`, `is_weakly_chordal`, `odd_hole_or_antihole`,
  `weak_chordality_certificate`, `tree_decomposition`, `treewidth`.
- More cliques / covers / colorings: Bron-Kerbosch variants, `is_clique`, `is_independent_set`,
  chordal maximum clique and independent set, chordal minimal separators,
  `clique_minimal_separator_decomposition`, `berge_certificate`, `number_of_triangles`; weighted,
  edge-based and bipartite vertex covers with `is_vertex_cover`; random greedy, exact (Brown),
  chordal and color-refinement colorings with `is_proper_coloring`.
- Decompositions: `heavy_path_decomposition`, `dulmage_mendelsohn_decomposition`.
- Advanced shortest paths: `alt_shortest_path`, `bidirectional_astar_shortest_path`,
  `batch_shortest_paths` (contraction hierarchies, transit node routing),
  `many_to_many_shortest_paths`, `multi_objective_shortest_paths` (Martin, label correcting),
  `closest_first`, `single_source_paths`, `negative_cycle`, `tree_center`; `delta_stepping_parallel`
  and `bounded_pruned_yen` options; `path_validator` callbacks for `k_shortest_paths` and
  `all_directed_paths`.
- Capacitated spanning trees (`capacitated_minimum_spanning_tree`: Esau-Williams, Ahuja-Orlin-Sharma
  local search), `cyclic_exchange_augmentation`, exact `densest_subgraph(algorithm="goldberg")`,
  `gon_k_center`, Boykov-Kolmogorov flow and cuts, LCA algorithms (binary lifting, Euler tour,
  heavy path, Tarjan, naive) with `all_lowest_common_ancestors`, `forest_isomorphism`,
  `color_refinement_isomorphism`, Blossom V `weighted_matching` with tuning options, and
  `exact_betweenness_centrality` (arbitrary precision).
- Traversal orders: `bfs`/`dfs` over all components, `bfs_depths`, `dfs_postorder`,
  `lex_bfs_order`, `maximum_cardinality_order`, `degeneracy_ordering`, `random_walk`;
  `strongly_connected_components` with Kosaraju and Gabow; `connected_component_of`, `path_exists`,
  `block_cutpoint_graph`; `TreeDynamicConnectivity`.
- `improve_tour` (2-opt), `contract_edge`, weighted `line_graph`, `cycle_to_path`, and the
  `layout_2d` framework (circular, random, Fruchterman-Reingold with Barnes-Hut, bipartite) with
  `rescale_layout`.
- Traversal and connectivity: `bfs`, `dfs`, `connected_components`,
  `strongly_connected_components`; `minimum_spanning_tree` (Kruskal, Prim, Borůvka).
- Flow: `maximum_flow` (Dinic, Edmonds-Karp, push-relabel) returning `MaximumFlow`.
- Scoring: degree, closeness, harmonic, betweenness (vertex and edge), PageRank, eigenvector and
  Katz centrality, coreness, clustering coefficients, triangle count.
- `coloring` (greedy, largest-degree-first, smallest-degree-last, saturation degree).
- `maximal_cliques`, `maximum_clique`, `greedy_independent_set`, `maximum_independent_set`,
  `vertex_cover`.
- `is_bipartite`, `bipartite_partition`, `is_dag`, `topological_sort`.

### Removed
- Everything from 1.x that is not listed above; it is being ported incrementally.
