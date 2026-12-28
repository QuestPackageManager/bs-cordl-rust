use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MethodImplAttributes")]
cordl_type! {
    #[il2cpp("System.Reflection", "MethodImplAttributes")]
    enum MethodImplAttributes: i32 {
        IL = 0i32,
        Native = 1i32,
        OPTIL = 2i32,
        CodeTypeMask = 3i32,
        ManagedMask = 4i32,
        NoInlining = 8i32,
        ForwardRef = 16i32,
        Synchronized = 32i32,
        NoOptimization = 64i32,
        PreserveSig = 128i32,
        AggressiveInlining = 256i32,
        SecurityMitigations = 1024i32,
        InternalCall = 4096i32,
        MaxMethodImplVal = 65535i32,
        ;
        Managed = IL,
        Runtime = CodeTypeMask,
        Unmanaged = ManagedMask,
    }
}
