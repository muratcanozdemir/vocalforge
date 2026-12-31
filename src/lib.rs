//! A singing voice computed one sample at a time, with no dependencies: vocal folds that buzz
//! and a throat and mouth that are a tube. It began as the vocal tract of
//! <https://github.com/muratcanozdemir/signalforge>.

pub mod fft;
pub mod folds;
pub mod glide;
pub mod instrument;
pub mod osc;
pub mod output;
pub mod room;
pub mod tract;
pub mod voice;
