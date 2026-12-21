use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+CallingConventions")]
cordl_type! {
    #[il2cpp("System.Reflection", "CallingConventions")]
    enum CallingConventions: i32 {
        Any = 3i32,
        ExplicitThis = 64i32,
        HasThis = 32i32,
        Standard = 1i32,
        VarArgs = 2i32,
    }
}
