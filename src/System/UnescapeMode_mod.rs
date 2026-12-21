use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UnescapeMode")]
cordl_type! {
    #[il2cpp("System", "UnescapeMode")]
    enum UnescapeMode: i32 {
        CopyOnly = 0i32,
        Escape = 1i32,
        EscapeUnescape = 3i32,
        Unescape = 2i32,
        UnescapeAll = 8i32,
        UnescapeAllOrThrow = 24i32,
        V1ToStringFlag = 4i32,
    }
}
