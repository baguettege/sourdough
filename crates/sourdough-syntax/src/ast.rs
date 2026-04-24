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
        #[derive(Debug, Clone)]
        pub enum $ident {
            $( $node($node) ),*
        }
        
        $(
            #[derive(Debug, Clone)]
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

pub type Program = Block;
