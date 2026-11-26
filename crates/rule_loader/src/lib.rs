//! Rule loader (specs/noyau/chargeur-de-regles.md): reads the text of a rule file, checks what the
//! file alone can tell, and evaluates its expressions. It reads no file itself and the kernel does
//! not depend on it. Refusals and errors are codes, never displayable strings.

mod eval;
mod expr;
mod load;

pub use eval::{EvalCause, EvalError, Inputs, evaluate};
pub use expr::Expr;
pub use load::{LoadCause, LoadError, Parameter, RuleDefinition, RuleType, Source, Step, load};
