use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+AttributeTargets")]
cordl_type! {
    #[il2cpp("System", "AttributeTargets")]
    enum AttributeTargets: i32 {
        All = 32767i32,
        Assembly = 1i32,
        Class = 4i32,
        Constructor = 32i32,
        Delegate = 4096i32,
        Enum = 16i32,
        Event = 512i32,
        Field = 256i32,
        GenericParameter = 16384i32,
        Interface = 1024i32,
        Method = 64i32,
        Module = 2i32,
        Parameter = 2048i32,
        Property = 128i32,
        ReturnValue = 8192i32,
        Struct = 8i32,
    }
}
