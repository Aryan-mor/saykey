//! Sayra core: catalog, model store, audio, recognition, language ID, dictation, post-processing,
//! history and settings. No UI or OS-integration dependencies, so all of it is unit-testable.

pub mod asr;
pub mod audio;
pub mod catalog;
pub mod dictation;
pub mod fsutil;
pub mod history;
pub mod hotkey;
pub mod legacy;
pub mod lid;
pub mod postproc;
pub mod settings;
pub mod store;
pub mod sync;
