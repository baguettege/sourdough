macro_rules! ast {
    (
        $ident:ident {
            $(
                $node:ident {
                    $( $field:ident: $ty:ty ),* $(,)?
                }
            ),* $(,)?
        }
    ) => {
        pub enum $ident {
            $( $node($node) ),*
        }
        
        $(
            pub struct $node {
                $( $field: $ty ),*
            }
        
            impl $node {
                pub fn new($( $field: $ty ),*) -> Self {
                    Self { $( $field ),* }
                }
                
                $(
                    pub fn $field(&self) -> &$ty {
                        &self.$field
                    }
                )*
            }

            impl From<$node> for $ident {
                fn from(node: $node) -> Self {
                    Self::$node(node)
                }
            }
        )*
    };
}

mod expr;
mod types;
mod stmt;
mod display;

pub use expr::*;
pub use stmt::*;
pub use types::*;

pub type Program = Vec<Stmt>;
