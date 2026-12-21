use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MemberTypes")]
cordl_type! {
    #[il2cpp("System.Reflection", "MemberTypes")]
    enum MemberTypes: i32 {
        All = 191i32,
        Constructor = 1i32,
        Custom = 64i32,
        Event = 2i32,
        Field = 4i32,
        Method = 8i32,
        NestedType = 128i32,
        Property = 16i32,
        TypeInfo = 32i32,
    }
}
