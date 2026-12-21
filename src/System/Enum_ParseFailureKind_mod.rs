use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Enum+ParseFailureKind")]
cordl_type! {
    #[il2cpp("System", "Enum/ParseFailureKind")]
    enum Enum_ParseFailureKind: i32 {
        Argument = 1i32,
        ArgumentNull = 2i32,
        ArgumentWithParameter = 3i32,
        None = 0i32,
        UnhandledException = 4i32,
    }
}
