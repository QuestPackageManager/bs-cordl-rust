use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+FieldAttributes")]
cordl_type! {
    #[il2cpp("System.Reflection", "FieldAttributes")]
    enum FieldAttributes: i32 {
        PrivateScope = 0i32,
        Private = 1i32,
        FamANDAssem = 2i32,
        Assembly = 3i32,
        Family = 4i32,
        FamORAssem = 5i32,
        Public = 6i32,
        FieldAccessMask = 7i32,
        Static = 16i32,
        InitOnly = 32i32,
        Literal = 64i32,
        NotSerialized = 128i32,
        HasFieldRVA = 256i32,
        SpecialName = 512i32,
        RTSpecialName = 1024i32,
        HasFieldMarshal = 4096i32,
        PinvokeImpl = 8192i32,
        HasDefault = 32768i32,
        ReservedMask = 38144i32,
    }
}
