//! Rule loader (specs/noyau/chargeur-de-regles.md): reads the text of a rule file and checks what
//! the file alone can tell. It reads no file itself and the kernel does not depend on it: the
//! definition it produces and its evaluation belong to the kernel. Refusals are codes, never
//! displayable strings.

mod load;
mod schema;

pub use load::{LoadCause, LoadError, load};
pub use schema::load_fact_type;
