use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+GotoExpressionKind")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "GotoExpressionKind")]
    enum GotoExpressionKind: i32 {
        Break = 2i32,
        Continue = 3i32,
        Goto = 0i32,
        Return = 1i32,
    }
}
