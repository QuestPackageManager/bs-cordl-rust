use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LabelScopeKind")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LabelScopeKind")]
    enum LabelScopeKind: i32 {
        Block = 1i32,
        Catch = 5i32,
        Expression = 8i32,
        Filter = 7i32,
        Finally = 6i32,
        Lambda = 3i32,
        Statement = 0i32,
        Switch = 2i32,
        Try = 4i32,
    }
}
