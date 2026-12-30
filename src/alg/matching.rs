//! Matchings in undirected graphs.

use dashu_int::IBig;
use indexmap::IndexSet;
use jgrapht::alg::matching::blossom::{
    BlossomNumber, BlossomVOptions, DualUpdateStrategy, InitializationType,
    KolmogorovWeightedMatching, KolmogorovWeightedPerfectMatching, ObjectiveSense,
};
use jgrapht::alg::matching::{
    DenseEdmonds, GreedyMaximumCardinalityMatching, GreedyWeightedMatching, HopcroftKarp,
    KuhnMunkres, MatchingAlgorithm, MaximumWeightBipartiteMatching, PathGrowingWeightedMatching,
    SparseEdmonds,
};
use jgrapht::alg::partition;
use jgrapht::{GraphExt as _, UndirectedGraph};
use num_bigint::BigInt;
use pyo3::IntoPyObjectExt;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyFrozenSet, PySet};

use crate::error::{GraphError, graph_error};
use crate::labels::{EdgeId, Labels, dispatch_undirected};

/// A matching: a set of edges no two of which share a vertex.
#[pyclass(module = "jgrapht", frozen)]
pub struct Matching {
    edges: Vec<Py<PyAny>>,
    /// a float, or an int for exact weights
    weight: Py<PyAny>,
    matched: Py<PySet>,
    perfect: bool,
    dual: Option<Py<MatchingDual>>,
}

#[pymethods]
impl Matching {
    /// The matched edges.
    #[getter]
    fn edges(&self, py: Python<'_>) -> Vec<Py<PyAny>> {
        self.edges.iter().map(|e| e.clone_ref(py)).collect()
    }

    /// Total weight of the matched edges, for every algorithm (``len(matching)`` is the
    /// cardinality). A float, or an exact ``int`` if the matching was computed with integer
    /// ``weights``.
    #[getter]
    fn weight(&self, py: Python<'_>) -> Py<PyAny> {
        self.weight.clone_ref(py)
    }

    /// The :class:`MatchingDual` that proves that the matching is optimal, if it was requested with
    /// ``dual=True``, else ``None``.
    #[getter]
    fn dual(&self, py: Python<'_>) -> Option<Py<MatchingDual>> {
        self.dual.as_ref().map(|d| d.clone_ref(py))
    }

    /// The matched vertices, as a set.
    #[getter]
    fn matched_vertices(&self, py: Python<'_>) -> Py<PySet> {
        self.matched.clone_ref(py)
    }

    /// Whether ``v`` is an endpoint of a matched edge.
    fn is_matched(&self, py: Python<'_>, v: Bound<'_, PyAny>) -> PyResult<bool> {
        self.matched.bind(py).contains(v)
    }

    /// Whether every vertex of the graph is matched.
    fn is_perfect(&self) -> bool {
        self.perfect
    }

    fn __len__(&self) -> usize {
        self.edges.len()
    }

    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(pyo3::types::PyList::new(py, self.edges(py))?
            .try_iter()?
            .into_any())
    }

    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let weight = self.weight.bind(py).repr()?;
        Ok(format!(
            "Matching(size={}, weight={weight})",
            self.edges.len()
        ))
    }
}

/// An optimal solution of the dual linear program of a weighted matching problem: a proof that a
/// :class:`Matching` of :func:`weighted_matching` or :func:`perfect_matching` is optimal.
///
/// It has a value for every vertex and for some *blossoms*, sets of an odd number (at least 3) of
/// vertices. The values are floats, or exact :class:`fractions.Fraction` objects if the matching was
/// computed with integer ``weights``.
#[pyclass(module = "jgrapht", frozen)]
pub struct MatchingDual {
    vertices: Py<PyDict>,
    blossoms: Py<PyDict>,
}

#[pymethods]
impl MatchingDual {
    /// ``{vertex: value}``, for all the vertices of the graph.
    #[getter]
    fn vertices(&self, py: Python<'_>) -> Py<PyDict> {
        self.vertices.clone_ref(py)
    }

    /// ``{frozenset of vertices: value}``, for the blossoms whose value is not zero.
    #[getter]
    fn blossoms(&self, py: Python<'_>) -> Py<PyDict> {
        self.blossoms.clone_ref(py)
    }

    fn __repr__(&self, py: Python<'_>) -> String {
        format!(
            "MatchingDual(vertices={}, blossoms={})",
            self.vertices.bind(py).len(),
            self.blossoms.bind(py).len()
        )
    }
}

/// Runs `$algo` (an expression yielding a `Result<Matching<usize, E>>`) and converts the result.
macro_rules! run {
    ($py:expr, $g:expr, $lab:expr, $algo:expr) => {{
        let m = $algo.map_err(graph_error)?;
        let matched = PySet::empty($py)?;
        for e in m.edges() {
            let (s, t) = $g.edge_endpoints(e).expect("matched edge is in the graph");
            matched.add($lab.vertex_obj($py, *s))?;
            matched.add($lab.vertex_obj($py, *t))?;
        }
        Ok(Matching {
            edges: $lab.edges($py, m.edges().iter().map(|e| e.eid())),
            weight: m.weight().into_py_any($py)?,
            matched: matched.unbind(),
            perfect: m.is_perfect(),
            dual: None,
        })
    }};
}

fn unknown(name: &str) -> PyErr {
    GraphError::new_err(format!("unknown algorithm {name:?}"))
}

/// A maximum cardinality matching in a general undirected graph.
/// ``algorithm`` is ``"sparse_edmonds"`` (default), ``"dense_edmonds"`` (both exact, Edmonds'
/// blossom algorithm) or ``"greedy"`` (a maximal matching, a 1/2-approximation).
#[pyfunction]
#[pyo3(signature = (graph, algorithm="sparse_edmonds"))]
fn maximum_matching(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    algorithm: &str,
) -> PyResult<Matching> {
    dispatch_undirected!(graph, |g, lab| {
        match algorithm {
            "sparse_edmonds" => run!(
                py,
                g,
                lab,
                SparseEdmonds::new(g).and_then(|mut a| a.matching())
            ),
            "dense_edmonds" => run!(
                py,
                g,
                lab,
                DenseEdmonds::new(g).and_then(|mut a| a.matching())
            ),
            "greedy" => run!(
                py,
                g,
                lab,
                GreedyMaximumCardinalityMatching::new(g, true).and_then(|mut a| a.matching())
            ),
            other => Err(unknown(other)),
        }
    })
}

/// Blossom V tuning knobs; see :func:`weighted_matching`.
fn blossom_options(
    initialization: &str,
    dual_update: &str,
    update_duals_before: bool,
    update_duals_after: bool,
) -> PyResult<BlossomVOptions> {
    let init = match initialization {
        "greedy" => InitializationType::Greedy,
        "none" => InitializationType::None,
        "fractional" => InitializationType::Fractional,
        other => {
            return Err(GraphError::new_err(format!(
                "unknown initialization {other:?}"
            )));
        }
    };
    let dual = match dual_update {
        "fixed_delta" => DualUpdateStrategy::MultipleTreeFixedDelta,
        "connected_components" => DualUpdateStrategy::MultipleTreeConnectedComponents,
        other => {
            return Err(GraphError::new_err(format!(
                "unknown dual update strategy {other:?}"
            )));
        }
    };
    Ok(BlossomVOptions::new(
        init,
        dual,
        update_duals_before,
        update_duals_after,
    ))
}

fn objective(name: &str) -> PyResult<ObjectiveSense> {
    match name {
        "minimize" => Ok(ObjectiveSense::Minimize),
        "maximize" => Ok(ObjectiveSense::Maximize),
        other => Err(GraphError::new_err(format!("unknown objective {other:?}"))),
    }
}

/// A number type of Blossom V, with its conversions to Python.
trait Number: BlossomNumber {
    fn weight_to_py(self, py: Python<'_>) -> PyResult<Py<PyAny>>;
    /// The dual value `self / scale`.
    fn dual_to_py(self, py: Python<'_>, scale: u32) -> PyResult<Py<PyAny>>;
}

impl Number for f64 {
    fn weight_to_py(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        self.into_py_any(py)
    }
    fn dual_to_py(self, py: Python<'_>, scale: u32) -> PyResult<Py<PyAny>> {
        (self / f64::from(scale)).into_py_any(py)
    }
}

fn fraction(py: Python<'_>, numerator: Py<PyAny>, denominator: u32) -> PyResult<Py<PyAny>> {
    let class = py.import("fractions")?.getattr("Fraction")?;
    Ok(class.call1((numerator, denominator))?.unbind())
}

impl Number for i128 {
    fn weight_to_py(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        self.into_py_any(py)
    }
    fn dual_to_py(self, py: Python<'_>, scale: u32) -> PyResult<Py<PyAny>> {
        fraction(py, self.weight_to_py(py)?, scale)
    }
}

impl Number for IBig {
    fn weight_to_py(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        BigInt::from_signed_bytes_le(&self.to_le_bytes()).into_py_any(py)
    }
    fn dual_to_py(self, py: Python<'_>, scale: u32) -> PyResult<Py<PyAny>> {
        fraction(py, self.weight_to_py(py)?, scale)
    }
}

/// The settings of a Blossom V run.
struct Blossom {
    options: BlossomVOptions,
    sense: ObjectiveSense,
    perfect: bool,
    dual: bool,
}

impl Blossom {
    /// Runs the algorithm with the integer weights `spec` (a dict or a function), or with the
    /// weights of the graph.
    fn run<G>(
        &self,
        py: Python<'_>,
        g: &G,
        lab: &Labels<'_>,
        spec: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Matching>
    where
        G: UndirectedGraph<Vertex = usize>,
        G::Edge: EdgeId,
    {
        let Some(spec) = spec else {
            let weights = g.edges_cloned().map(|e| g.weight_of(&e)).collect();
            return self.run_with(py, g, lab, weights);
        };
        let weights = g
            .edges_cloned()
            .map(|e| integer_weight(spec, lab.edge_obj(py, e.eid())))
            .collect::<PyResult<Vec<BigInt>>>()?;
        // the reduction to a perfect matching doubles the number of vertices
        let n = 2 * g.vertex_count();
        let small: Option<Vec<i128>> = weights.iter().map(|w| w.try_into().ok()).collect();
        match small {
            Some(small) if i128::check_weights(&small, n).is_ok() => {
                self.run_with(py, g, lab, small)
            }
            _ => {
                let big = weights
                    .iter()
                    .map(|w| IBig::from_le_bytes(&w.to_signed_bytes_le()))
                    .collect();
                self.run_with(py, g, lab, big)
            }
        }
    }

    fn run_with<G, N: Number>(
        &self,
        py: Python<'_>,
        g: &G,
        lab: &Labels<'_>,
        weights: Vec<N>,
    ) -> PyResult<Matching>
    where
        G: UndirectedGraph<Vertex = usize>,
        G::Edge: EdgeId,
    {
        let (options, sense) = (self.options, self.sense);
        // the dual values as pairs of a set of vertices and its value, times `scale`
        let mut duals: Vec<(Vec<usize>, N)> = Vec::new();
        let (result, weight, scale) = if self.perfect {
            let mut a = KolmogorovWeightedPerfectMatching::with_weights(g, weights, options, sense)
                .map_err(graph_error)?;
            let result: PyResult<Matching> = run!(py, g, lab, a.matching());
            let result = result?;
            if self.dual {
                let solution = a.dual_solution().map_err(graph_error)?;
                for (set, value) in solution.dual_variables() {
                    duals.push((set.iter().copied().collect(), value.clone()));
                }
            }
            let scale = if N::DOUBLES_WEIGHTS { 2 } else { 1 };
            (result, a.exact_weight().map_err(graph_error)?, scale)
        } else {
            let mut a = KolmogorovWeightedMatching::with_weights(g, weights, options, sense)
                .map_err(graph_error)?;
            let result: PyResult<Matching> = run!(py, g, lab, a.matching());
            let result = result?;
            let mut scale = 1;
            if self.dual {
                let solution = a.dual_solution().map_err(graph_error)?;
                scale = solution.scale();
                for (v, value) in solution.vertex_duals() {
                    duals.push((vec![*v], value.clone()));
                }
                for (set, value) in solution.blossom_duals() {
                    duals.push((set.iter().copied().collect(), value.clone()));
                }
            }
            (result, a.exact_weight().map_err(graph_error)?, scale)
        };
        let dual = if self.dual {
            let zero = N::zero().dual_to_py(py, 1)?;
            let vertices =
                lab.vertex_dict(py, g.vertices_cloned().map(|v| (v, zero.clone_ref(py))))?;
            let blossoms = PyDict::new(py);
            for (set, value) in duals {
                let value = value.dual_to_py(py, scale)?;
                if let [v] = set[..] {
                    vertices.set_item(lab.vertex_obj(py, v), value)?;
                } else {
                    blossoms.set_item(PyFrozenSet::new(py, lab.vertices(py, set))?, value)?;
                }
            }
            let (vertices, blossoms) = (vertices.unbind(), blossoms.unbind());
            Some(Py::new(py, MatchingDual { vertices, blossoms })?)
        } else {
            None
        };
        Ok(Matching {
            weight: weight.weight_to_py(py)?,
            dual,
            ..result
        })
    }
}

/// The weight of an edge in `spec`, a dict or a function.
fn integer_weight(spec: &Bound<'_, PyAny>, edge: Py<PyAny>) -> PyResult<BigInt> {
    let edge = edge.bind(spec.py());
    if let Ok(d) = spec.cast::<PyDict>() {
        match d.get_item(edge)? {
            Some(w) => w.extract(),
            None => Err(GraphError::new_err(format!(
                "weights has no weight for the edge {}",
                edge.repr()?
            ))),
        }
    } else if spec.is_callable() {
        spec.call1((edge,))?.extract()
    } else {
        Err(pyo3::exceptions::PyTypeError::new_err(
            "weights must be a dict or a function",
        ))
    }
}

/// A maximum weight matching in a general undirected graph.
///
/// ``algorithm`` is ``"path_growing"`` (default; a 1/2-approximation), ``"greedy"`` (also a
/// 1/2-approximation) or ``"blossom"`` (exact, Kolmogorov's Blossom V; ``objective`` is
/// ``"maximize"`` (default) or ``"minimize"``). Blossom V can be tuned with ``initialization``
/// (``"greedy"``, ``"none"`` or ``"fractional"``), ``dual_update`` (``"fixed_delta"`` or
/// ``"connected_components"``), ``update_duals_before`` and ``update_duals_after``.
///
/// With ``"blossom"``, ``weights`` (a dict from edge to ``int``, or a function of an edge) replaces
/// the weights of the graph with integers of any size. The computation is then exact, and so is
/// ``weight`` of the result, an ``int``. With ``dual=True`` the result has a :class:`MatchingDual`
/// ``dual``, with a value ``u[v]`` for every vertex and ``z[B]`` for the blossoms. For a maximum:
///
/// * all values are at least 0, and ``u[v]`` is 0 if ``v`` is not matched;
/// * for every edge between two vertices ``a`` and ``b``, ``u[a] + u[b]`` plus ``z[B]`` for the
///   blossoms ``B`` with both ``a`` and ``b`` is at least the weight of the edge, and equal to it
///   for a matched edge;
/// * the weight of the matching is the sum of all ``u[v]`` and all ``z[B] * (len(B) // 2)``.
///
/// For a minimum, the inequalities are the other way round.
#[pyfunction]
#[pyo3(signature = (
    graph, algorithm="path_growing", objective="maximize", initialization="greedy",
    dual_update="fixed_delta", update_duals_before=true, update_duals_after=false, weights=None,
    dual=false,
))]
#[allow(clippy::too_many_arguments)]
fn weighted_matching(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    algorithm: &str,
    objective: &str,
    initialization: &str,
    dual_update: &str,
    update_duals_before: bool,
    update_duals_after: bool,
    weights: Option<&Bound<'_, PyAny>>,
    dual: bool,
) -> PyResult<Matching> {
    let sense = self::objective(objective)?;
    let options = blossom_options(
        initialization,
        dual_update,
        update_duals_before,
        update_duals_after,
    )?;
    if algorithm != "blossom" && (weights.is_some() || dual) {
        return Err(GraphError::new_err(
            "weights and dual need algorithm=\"blossom\"",
        ));
    }
    let blossom = Blossom {
        options,
        sense,
        perfect: false,
        dual,
    };
    dispatch_undirected!(graph, |g, lab| {
        match algorithm {
            "path_growing" => run!(
                py,
                g,
                lab,
                PathGrowingWeightedMatching::new(g).and_then(|mut a| a.matching())
            ),
            "greedy" => run!(
                py,
                g,
                lab,
                GreedyWeightedMatching::new(g, false).and_then(|mut a| a.matching())
            ),
            "blossom" => blossom.run(py, g, &lab, weights),
            other => Err(unknown(other)),
        }
    })
}

/// A minimum or maximum weight perfect matching (Kolmogorov's Blossom V). ``objective`` is
/// ``"minimize"`` (default) or ``"maximize"``; the tuning options are those of
/// :func:`weighted_matching`. Raises :class:`GraphError` if the graph has no perfect matching.
///
/// ``weights`` replaces the weights of the graph with integers for an exact computation, as in
/// :func:`weighted_matching`. With ``dual=True`` the result has a :class:`MatchingDual` ``dual``,
/// with a value ``u[v]`` for every vertex and ``z[B]`` for the blossoms. Its conditions differ from
/// those of :func:`weighted_matching`: here the blossoms count the edges that *leave* them. For a
/// minimum:
///
/// * ``z[B]`` is at least 0, while ``u[v]`` can have any sign;
/// * for every edge between two vertices ``a`` and ``b``, ``u[a] + u[b]`` plus ``z[B]`` for the
///   blossoms ``B`` with exactly one of ``a`` and ``b`` is at most the weight of the edge, and equal
///   to it for a matched edge;
/// * the weight of the matching is the sum of all ``u[v]`` and all ``z[B]``.
///
/// For a maximum, the inequalities are the other way round.
#[pyfunction]
#[pyo3(signature = (
    graph, objective="minimize", initialization="greedy", dual_update="fixed_delta",
    update_duals_before=true, update_duals_after=false, weights=None, dual=false,
))]
#[allow(clippy::too_many_arguments)]
fn perfect_matching(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    objective: &str,
    initialization: &str,
    dual_update: &str,
    update_duals_before: bool,
    update_duals_after: bool,
    weights: Option<&Bound<'_, PyAny>>,
    dual: bool,
) -> PyResult<Matching> {
    let sense = self::objective(objective)?;
    let options = blossom_options(
        initialization,
        dual_update,
        update_duals_before,
        update_duals_after,
    )?;
    let blossom = Blossom {
        options,
        sense,
        perfect: true,
        dual,
    };
    dispatch_undirected!(graph, |g, lab| blossom.run(py, g, &lab, weights))
}

/// The two vertex sets of a bipartite graph: the given ones, or a computed bipartition.
macro_rules! sides {
    ($g:expr, $lab:expr, $py:expr, $left:expr, $right:expr) => {{
        match ($left, $right) {
            (Some(l), Some(r)) => {
                let ids = |items: &Vec<Bound<'_, PyAny>>| -> PyResult<Vec<usize>> {
                    items.iter().map(|v| $lab.vertex_id($py, v)).collect()
                };
                (ids(&l)?, ids(&r)?)
            }
            (None, None) => partition::bipartite_partition($g).ok_or_else(|| {
                GraphError::new_err("graph is not bipartite; supply the partitions")
            })?,
            _ => return Err(GraphError::new_err("give both partitions or neither")),
        }
    }};
}

/// A maximum cardinality matching in a bipartite graph (Hopcroft-Karp). If the two vertex sets
/// are omitted, a bipartition of the graph is computed.
#[pyfunction]
#[pyo3(signature = (graph, left=None, right=None))]
fn bipartite_maximum_matching(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    left: Option<Vec<Bound<'_, PyAny>>>,
    right: Option<Vec<Bound<'_, PyAny>>>,
) -> PyResult<Matching> {
    dispatch_undirected!(graph, |g, lab| {
        let (l, r) = sides!(g, lab, py, left, right);
        run!(
            py,
            g,
            lab,
            HopcroftKarp::new(g, l, r).and_then(|mut a| a.matching())
        )
    })
}

/// A maximum weight matching in a bipartite graph. If the two vertex sets are omitted, a
/// bipartition of the graph is computed.
#[pyfunction]
#[pyo3(signature = (graph, left=None, right=None))]
fn bipartite_maximum_weight_matching(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    left: Option<Vec<Bound<'_, PyAny>>>,
    right: Option<Vec<Bound<'_, PyAny>>>,
) -> PyResult<Matching> {
    dispatch_undirected!(graph, |g, lab| {
        let (l, r) = sides!(g, lab, py, left, right);
        let (l, r): (IndexSet<usize>, IndexSet<usize>) =
            (l.into_iter().collect(), r.into_iter().collect());
        run!(
            py,
            g,
            lab,
            MaximumWeightBipartiteMatching::new(g, l, r).and_then(|mut a| a.matching())
        )
    })
}

/// A minimum weight perfect matching in a *complete* bipartite graph with equally sized sides
/// (Kuhn-Munkres / Hungarian method). If the vertex sets are omitted, a bipartition is computed.
#[pyfunction]
#[pyo3(signature = (graph, left=None, right=None))]
fn bipartite_minimum_weight_perfect_matching(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    left: Option<Vec<Bound<'_, PyAny>>>,
    right: Option<Vec<Bound<'_, PyAny>>>,
) -> PyResult<Matching> {
    dispatch_undirected!(graph, |g, lab| {
        let (l, r) = sides!(g, lab, py, left, right);
        let (l, r): (IndexSet<usize>, IndexSet<usize>) =
            (l.into_iter().collect(), r.into_iter().collect());
        run!(py, g, lab, KuhnMunkres::new(g, l, r).matching())
    })
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Matching>()?;
    m.add_class::<MatchingDual>()?;
    m.add_function(wrap_pyfunction!(maximum_matching, m)?)?;
    m.add_function(wrap_pyfunction!(weighted_matching, m)?)?;
    m.add_function(wrap_pyfunction!(perfect_matching, m)?)?;
    m.add_function(wrap_pyfunction!(bipartite_maximum_matching, m)?)?;
    m.add_function(wrap_pyfunction!(bipartite_maximum_weight_matching, m)?)?;
    m.add_function(wrap_pyfunction!(
        bipartite_minimum_weight_perfect_matching,
        m
    )?)?;
    Ok(())
}
