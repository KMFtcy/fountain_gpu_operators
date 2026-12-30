//! Python adapter for upstream fountain_engine's delayed execution mode.
use engine::{
    CodeParams, CodeScheme, CodeType, DecodeStatus, Decoder, DecodingConfig, DegreeSetFn,
    InactivationStrategy, Operation, PrecodePair, SubstitutionMethod,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::collections::HashSet;
use std::sync::Arc;

/// One explicit binary LT equation per received packet, in arrival order.
struct Lt {
    k: usize,
    rows: Arc<Vec<Vec<usize>>>,
    max_inactive: usize,
}

impl CodeScheme for Lt {
    fn get_params(&self) -> CodeParams {
        CodeParams::new_without_pre_inact(self.k, 0, 0)
    }

    fn code_type(&self) -> CodeType {
        CodeType::Ordinary
    }

    fn create_degree_set_fn(&self) -> DegreeSetFn {
        let rows = Arc::clone(&self.rows);
        let k = self.k;
        // The engine reserves IDs 0..k for source symbols.
        Box::new(move |id| rows[id - k].clone())
    }

    fn create_precode(&self) -> PrecodePair {
        (None, None)
    }

    fn decoding_config(&self) -> DecodingConfig {
        DecodingConfig {
            max_inactive_num: self.max_inactive,
            inac_strategy: InactivationStrategy::MinDegree,
            subs_method: SubstitutionMethod::Direct,
        }
    }
}

/// An ordered Rust operation trace. No payload bytes are stored here.
#[pyclass(frozen, module = "fountain_engine")]
struct DecodePlan {
    #[pyo3(get)]
    decoded: bool,
    #[pyo3(get)]
    consumed: usize,
    trace: Vec<Operation>,
}

#[pymethods]
impl DecodePlan {
    #[getter]
    fn num_operations(&self) -> usize {
        self.trace.len()
    }

    /// Materialize the engine's operations as Python dictionaries for inspection.
    #[getter]
    fn operations<'py>(&self, py: Python<'py>) -> PyResult<Vec<Bound<'py, PyDict>>> {
        self.trace.iter().map(|op| operation_dict(py, op)).collect()
    }
}

// Preserve the upstream variant and field names, including coded_id -> data_id.
fn operation_dict<'py>(py: Python<'py>, op: &Operation) -> PyResult<Bound<'py, PyDict>> {
    use Operation::*;
    let dict = PyDict::new(py);
    macro_rules! export {
        ($($name:ident { $($field:ident),+ }),+ $(,)?) => {
            match op {
                $($name { $($field),+ } => {
                    dict.set_item("op", stringify!($name))?;
                    $(dict.set_item(stringify!($field), $field)?;)+
                }),+
            }
        };
    }
    export! {
        EnsureZero { list_id }, EnsureZeroOne { id }, EnsureZeroRange { start, end },
        MultiplyAlpha { id }, MultiplyScalar { scalar, id },
        AddOneToVector { src_id, target_id }, AddTwoToVector { s0, s1, target_id },
        AddThreeToVector { s0, s1, s2, target_id }, AddToVector { list_id, target_id },
        BroadcastAdd { src_id, target_ids }, MulAdd { src_id, scalar, target_id },
        MoveTo { src_id, target_id }, MoveToN { src_start, dst_start, count },
        CopyTo { src_id, target_id }, CopyToN { src_start, dst_start, count },
        Remove { id }, InfoCodedVector { coded_id, data_id },
    }
    Ok(dict)
}

/// Plan binary LT decoding from rows of distinct zero-based source indices.
/// Stop at the first solvable prefix. Set max_inactive=0 to use BP alone.
#[pyfunction]
#[pyo3(signature = (k, rows, *, max_inactive=None))]
fn decode_plan(
    py: Python<'_>,
    k: usize,
    rows: Vec<Vec<usize>>,
    max_inactive: Option<usize>,
) -> PyResult<DecodePlan> {
    if k == 0 {
        return Err(PyValueError::new_err("k must be positive"));
    }
    let max_inactive = max_inactive.unwrap_or(k.min(512));
    if max_inactive > k {
        return Err(PyValueError::new_err("max_inactive cannot exceed k"));
    }
    let mut seen = HashSet::new();
    for (i, row) in rows.iter().enumerate() {
        seen.clear();
        if row.is_empty() || row.iter().any(|&id| id >= k || !seen.insert(id)) {
            return Err(PyValueError::new_err(format!(
                "rows[{i}] must contain distinct source indices in [0, {k}) and cannot be empty"
            )));
        }
    }

    Ok(py.detach(move || {
        let scheme = Lt {
            k,
            rows: Arc::new(rows),
            max_inactive,
        };
        let mut decoder = Decoder::new(&scheme);
        let mut consumed = 0;
        for j in 0..scheme.rows.len() {
            consumed += 1;
            if decoder.add_coded_id(k + j) == DecodeStatus::Decoded {
                break;
            }
        }
        DecodePlan {
            decoded: decoder.decode_status() == DecodeStatus::Decoded,
            consumed,
            trace: decoder.move_new_operations(),
        }
    }))
}

#[pymodule]
fn fountain_engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<DecodePlan>()?;
    m.add_function(wrap_pyfunction!(decode_plan, m)?)?;
    Ok(())
}
