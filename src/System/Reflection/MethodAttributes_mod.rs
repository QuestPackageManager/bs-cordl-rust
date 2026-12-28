use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MethodAttributes")]
cordl_type! {
    #[il2cpp("System.Reflection", "MethodAttributes")]
    enum MethodAttributes: i32 {
        PrivateScope = 0i32,
        Private = 1i32,
        FamANDAssem = 2i32,
        Assembly = 3i32,
        Family = 4i32,
        FamORAssem = 5i32,
        Public = 6i32,
        MemberAccessMask = 7i32,
        UnmanagedExport = 8i32,
        Static = 16i32,
        Final = 32i32,
        Virtual = 64i32,
        HideBySig = 128i32,
        NewSlot = 256i32,
        CheckAccessOnOverride = 512i32,
        Abstract = 1024i32,
        SpecialName = 2048i32,
        RTSpecialName = 4096i32,
        PinvokeImpl = 8192i32,
        HasSecurity = 16384i32,
        RequireSecObject = 32768i32,
        ReservedMask = 53248i32,
        ;
        ReuseSlot = PrivateScope,
        VtableLayoutMask = NewSlot,
    }
}
