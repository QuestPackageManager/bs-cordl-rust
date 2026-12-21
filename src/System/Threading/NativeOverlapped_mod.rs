use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+NativeOverlapped")]
cordl_type! {
    #[il2cpp("System.Threading", "NativeOverlapped", feature = "System+Threading+NativeOverlapped")]
    struct NativeOverlapped {
        fields {
            pub InternalLow: crate::System::IntPtr,
            pub InternalHigh: crate::System::IntPtr,
            pub OffsetLow: i32,
            pub OffsetHigh: i32,
            pub EventHandle: crate::System::IntPtr,
        }
    }
}
