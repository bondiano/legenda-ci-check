//! Движок историй «Легенды»: граф ветвей, диалоги, сторилеты, квесты и реплики
//! по контексту. Это данные и интерпретаторы без Bevy: игра вызывает их из
//! своих систем, а тесты вызывают без кадров. Ни времени, ни глобального
//! генератора, ни порядка обхода `HashMap` в результате.
pub mod graph;
pub use graph::*;

pub mod state;
pub use state::*;

pub mod dialogue;
pub use dialogue::*;

pub mod storylets;
pub use storylets::*;

pub mod quest;
pub use quest::*;

pub mod barks;
pub use barks::*;

pub mod chapter;
pub use chapter::*;
