//! Loads the two networks and runs one step of each.

use std::{fmt, sync::Arc};

use rten::{Model, ModelOptions, NodeId, RunOptions, ThreadPool, ValueOrView};
use rten_tensor::{NdTensor, prelude::*};

use crate::{
    Sentence,
    letters::{Letters, Shape},
};

/// More threads made short sentences slower.
const THREADS: usize = 1;
/// The model was made for sentences up to this length.
const LONGEST_INPUT: usize = 249;

/// The contents of the files in `data/sentence-model`.
#[derive(Debug, Clone, Copy)]
pub struct ModelFiles {
    pub encoder: &'static [u8],
    pub decoder: &'static [u8],
    pub letters: &'static str,
}

/// The model did not work. Typing goes on without it.
#[derive(Debug)]
pub struct ModelError(String);

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "The sentence model failed: {}", self.0)
    }
}

impl std::error::Error for ModelError {}

impl ModelError {
    fn new(problem: impl fmt::Display) -> Self {
        Self(problem.to_string())
    }
}

/// Rows of numbers for the decoder: (texts, heads, letters, width).
pub(crate) type Memory = NdTensor<f32, 4>;

pub struct SentenceModel {
    encoder: Network,
    decoder: Network,
    pub(crate) letters: Letters,
    threads: Arc<ThreadPool>,
}

impl fmt::Debug for SentenceModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SentenceModel").finish_non_exhaustive()
    }
}

struct Network {
    model: Model,
    inputs: Vec<NodeId>,
    outputs: Vec<NodeId>,
}

impl SentenceModel {
    /// Prepares the model. This takes a moment, so it is best done in the background.
    pub fn load(files: ModelFiles) -> Result<Self, ModelError> {
        let letters = Letters::parse(files.letters).map_err(ModelError)?;
        let layers = 0..letters.shape.layers;
        let names = |kinds: &[&str]| -> Vec<String> {
            let of_kind = |kind: &&str| {
                let kind = (*kind).to_owned();
                layers.clone().map(move |layer| format!("{kind}{layer}"))
            };
            kinds.iter().flat_map(of_kind).collect()
        };
        let mut inputs = vec!["tok".to_owned(), "pos".to_owned()];
        inputs.extend(names(&["pk", "pv", "xk", "xv"]));
        let mut outputs = vec!["logits".to_owned()];
        outputs.extend(names(&["k", "v"]));
        Ok(Self {
            encoder: Network::load(files.encoder, &["src".to_owned()], &names(&["xk", "xv"]))?,
            decoder: Network::load(files.decoder, &inputs, &outputs)?,
            threads: Arc::new(ThreadPool::with_num_threads(THREADS)),
            letters,
        })
    }

    /// Reads what was typed. The answer can then be asked for texts.
    pub fn read(self: &Arc<Self>, typed: &str) -> Result<Sentence, ModelError> {
        let end = typed.char_indices().nth(LONGEST_INPUT);
        let typed = end.map_or(typed, |(end, _)| &typed[..end]);
        let letters = self.letters.typed(typed);
        let length = letters.len();
        let input = NdTensor::from_data([1, length], letters);
        let heard = self.encoder.run(vec![input.into()], &self.threads)?;
        Ok(Sentence::new(Arc::clone(self), heard, length))
    }

    pub(crate) fn shape(&self) -> Shape {
        self.letters.shape
    }

    /// Adds the letter `last` to each text. Returns how likely every letter is
    /// to come next, and replaces the memory of the texts, `past`. All texts
    /// share what was `heard`.
    pub(crate) fn next(
        &self,
        last: Vec<i32>,
        position: usize,
        past: &mut Vec<Memory>,
        heard: &[Memory],
    ) -> Result<NdTensor<f32, 2>, ModelError> {
        let texts = last.len();
        let position = i32::try_from(position).map_err(ModelError::new)?;
        let mut inputs: Vec<ValueOrView<'_>> = vec![
            NdTensor::from_data([texts], last).into(),
            NdTensor::from_data([1], vec![position]).into(),
        ];
        for part in std::mem::take(past) {
            inputs.push(part.into());
        }
        for part in heard {
            inputs.push(part.view().into());
        }
        let mut outputs = self.decoder.run_all(inputs, &self.threads)?.into_iter();
        let scores = outputs.next().ok_or(ModelError::new("no output"))?;
        let memories = outputs.map(|output| output.try_into().map_err(ModelError::new));
        *past = memories.collect::<Result<_, _>>()?;
        scores.try_into().map_err(ModelError::new)
    }
}

impl Network {
    fn load(
        file: &'static [u8],
        inputs: &[String],
        outputs: &[String],
    ) -> Result<Self, ModelError> {
        let mut options = ModelOptions::with_all_ops();
        // Needs a little more memory, but is much faster.
        options.prepack_weights(true);
        let model = options.load_static_slice(file).map_err(ModelError::new)?;
        let ids = |names: &[String]| -> Result<Vec<NodeId>, ModelError> {
            let id = |name: &String| model.node_id(name).map_err(ModelError::new);
            names.iter().map(id).collect()
        };
        let (inputs, outputs) = (ids(inputs)?, ids(outputs)?);
        Ok(Self {
            model,
            inputs,
            outputs,
        })
    }

    fn run_all(
        &self,
        inputs: Vec<ValueOrView<'_>>,
        threads: &Arc<ThreadPool>,
    ) -> Result<Vec<rten::Value>, ModelError> {
        let options = RunOptions::default().with_thread_pool(Some(Arc::clone(threads)));
        let inputs = self.inputs.iter().copied().zip(inputs).collect();
        self.model
            .run(inputs, &self.outputs, Some(options))
            .map_err(ModelError::new)
    }

    fn run(
        &self,
        inputs: Vec<ValueOrView<'_>>,
        threads: &Arc<ThreadPool>,
    ) -> Result<Vec<Memory>, ModelError> {
        let outputs = self.run_all(inputs, threads)?.into_iter();
        let memories = outputs.map(|output| output.try_into().map_err(ModelError::new));
        memories.collect()
    }
}
