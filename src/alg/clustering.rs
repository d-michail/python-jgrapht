//! Clustering and modularity.

use std::collections::HashSet;

use jgrapht::alg::clustering::{
    GirvanNewmanClustering, GreedyModularityAlgorithm, LeidenClustering, LouvainClustering,
    OverlappingClustering, Quality, UndirectedModularityMeasurer,
    k_spanning_tree_clustering as rust_k_spanning_tree,
    label_propagation as rust_label_propagation,
};
use jgrapht::alg::interfaces::ClusteringAlgorithm;
use pyo3::prelude::*;
use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::error::{GraphError, graph_error};
use crate::labels::{dispatch, dispatch_undirected};

fn rng(seed: Option<u64>) -> StdRng {
    match seed {
        Some(s) => StdRng::seed_from_u64(s),
        None => StdRng::from_os_rng(),
    }
}

/// Communities found by label propagation, as lists of vertices. ``seed`` makes it reproducible.
#[pyfunction]
#[pyo3(signature = (graph, max_iterations=100, seed=None))]
fn label_propagation_clustering(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    max_iterations: usize,
    seed: Option<u64>,
) -> PyResult<Vec<Vec<Py<PyAny>>>> {
    dispatch!(graph, |g, lab| {
        let clusters = rust_label_propagation(g, max_iterations, &mut rng(seed));
        Ok(clusters.into_iter().map(|c| lab.vertices(py, c)).collect())
    })
}

/// ``k`` clusters obtained by cutting the ``k - 1`` heaviest edges of a minimum spanning tree.
#[pyfunction]
fn k_spanning_tree_clustering(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    k: usize,
) -> PyResult<Vec<Vec<Py<PyAny>>>> {
    dispatch!(graph, |g, lab| {
        let clusters = rust_k_spanning_tree(g, k).map_err(graph_error)?;
        Ok(clusters.into_iter().map(|c| lab.vertices(py, c)).collect())
    })
}

/// ``k`` clusters from the Girvan-Newman algorithm (repeatedly removing the edge of highest
/// betweenness).
#[pyfunction]
fn girvan_newman_clustering(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    k: usize,
) -> PyResult<Vec<Vec<Py<PyAny>>>> {
    dispatch!(graph, |g, lab| {
        let clustering = GirvanNewmanClustering::new(g, k)
            .and_then(|a| a.clustering())
            .map_err(graph_error)?;
        Ok(clustering
            .iter()
            .map(|c| lab.vertices(py, c.iter().copied()))
            .collect())
    })
}

/// Communities from greedy modularity maximization (Clauset-Newman-Moore).
#[pyfunction]
fn greedy_modularity_clustering(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
) -> PyResult<Vec<Vec<Py<PyAny>>>> {
    dispatch!(graph, |g, lab| {
        let clustering = GreedyModularityAlgorithm::new(g)
            .clustering()
            .map_err(graph_error)?;
        Ok(clustering
            .iter()
            .map(|c| lab.vertices(py, c.iter().copied()))
            .collect())
    })
}

/// Communities of an undirected graph by the Louvain method, as lists of vertices.
///
/// Edge weights must be finite and non-negative. A larger ``resolution`` gives smaller
/// communities. ``seed`` makes the result reproducible. A community may be internally
/// disconnected; :func:`leiden_clustering` refines communities to avoid that.
#[pyfunction]
#[pyo3(signature = (graph, resolution=1.0, seed=None))]
fn louvain_clustering(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    resolution: f64,
    seed: Option<u64>,
) -> PyResult<Vec<Vec<Py<PyAny>>>> {
    dispatch_undirected!(graph, |g, lab| {
        let clustering = LouvainClustering::new(g, resolution, rng(seed))
            .and_then(|a| a.clustering())
            .map_err(graph_error)?;
        Ok(clustering
            .iter()
            .map(|c| lab.vertices(py, c.iter().copied()))
            .collect())
    })
}

/// Communities of an undirected graph by the Leiden method, as lists of vertices.
///
/// ``quality`` is the function to maximize: ``"modularity"``, where a larger ``resolution``
/// gives smaller communities, or ``"cpm"`` (Constant Potts Model), where ``resolution`` is the
/// density a community has to exceed. Iterations stop after ``max_iterations``, or when one
/// improves the quality by at most the relative ``tolerance``. Edge weights must be finite and
/// non-negative. ``seed`` makes the result reproducible.
#[pyfunction]
#[pyo3(signature = (graph, resolution=1.0, quality="modularity", max_iterations=100, tolerance=1e-3, seed=None))]
fn leiden_clustering(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    resolution: f64,
    quality: &str,
    max_iterations: usize,
    tolerance: f64,
    seed: Option<u64>,
) -> PyResult<Vec<Vec<Py<PyAny>>>> {
    let quality = match quality {
        "modularity" => Quality::Modularity,
        "cpm" => Quality::Cpm,
        other => {
            return Err(GraphError::new_err(format!(
                "unknown quality {other:?}; expected \"modularity\" or \"cpm\""
            )));
        }
    };
    dispatch_undirected!(graph, |g, lab| {
        let clustering = LeidenClustering::new(g, resolution, quality, rng(seed))
            .and_then(|a| a.with_max_iterations(max_iterations))
            .and_then(|a| a.with_tolerance(tolerance))
            .and_then(|a| a.clustering())
            .map_err(graph_error)?;
        Ok(clustering
            .iter()
            .map(|c| lab.vertices(py, c.iter().copied()))
            .collect())
    })
}

/// Overlapping communities by friendship group inference (Rees and Gallagher), as lists of
/// vertices.
///
/// Unlike the other clusterings this is not a partition: a vertex may belong to several
/// clusters, and isolated vertices belong to none. ``radius`` is the radius of the egonet of each
/// vertex in which friendship groups are sought; ``0`` finds no clusters.
#[pyfunction]
#[pyo3(signature = (graph, radius=1))]
fn overlapping_clustering(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    radius: usize,
) -> PyResult<Vec<Vec<Py<PyAny>>>> {
    dispatch!(graph, |g, lab| {
        let clustering = OverlappingClustering::new(g)
            .radius(radius)
            .clustering()
            .map_err(graph_error)?;
        Ok(clustering
            .iter()
            .map(|c| lab.vertices(py, c.iter().copied()))
            .collect())
    })
}

/// The modularity of a partition of an undirected graph; ``clusters`` is a list of vertex
/// collections covering every vertex exactly once.
#[pyfunction]
fn modularity(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    clusters: Vec<Vec<Bound<'_, PyAny>>>,
) -> PyResult<f64> {
    dispatch_undirected!(graph, |g, lab| {
        let sets: Vec<HashSet<usize>> = clusters
            .iter()
            .map(|c| {
                c.iter()
                    .map(|v| lab.vertex_id(py, v))
                    .collect::<PyResult<_>>()
            })
            .collect::<PyResult<_>>()?;
        UndirectedModularityMeasurer::new(g)
            .and_then(|m| m.modularity(&sets))
            .map_err(graph_error)
    })
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(label_propagation_clustering, m)?)?;
    m.add_function(wrap_pyfunction!(k_spanning_tree_clustering, m)?)?;
    m.add_function(wrap_pyfunction!(girvan_newman_clustering, m)?)?;
    m.add_function(wrap_pyfunction!(greedy_modularity_clustering, m)?)?;
    m.add_function(wrap_pyfunction!(overlapping_clustering, m)?)?;
    m.add_function(wrap_pyfunction!(louvain_clustering, m)?)?;
    m.add_function(wrap_pyfunction!(leiden_clustering, m)?)?;
    m.add_function(wrap_pyfunction!(modularity, m)?)?;
    Ok(())
}
