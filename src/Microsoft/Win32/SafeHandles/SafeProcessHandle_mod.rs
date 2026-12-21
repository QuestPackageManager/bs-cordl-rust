use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Microsoft+Win32+SafeHandles+SafeProcessHandle")]
cordl_type! {
    #[il2cpp("Microsoft.Win32.SafeHandles", "SafeProcessHandle", feature = "Microsoft+Win32+SafeHandles+SafeProcessHandle")]
    class SafeProcessHandle: crate::Microsoft::Win32::SafeHandles::SafeHandleZeroOrMinusOneIsInvalid {
        methods {
            ctor fn New_IntPtr0(handle: crate::System::IntPtr);
            ctor fn New__cordl_bool1(existingHandle: crate::System::IntPtr, ownsHandle: bool);
            virtual(7) fn ReleaseHandle() -> bool;
            inst fn _ctor_IntPtr0(handle: crate::System::IntPtr) = ".ctor";
            inst fn _ctor__cordl_bool1(existingHandle: crate::System::IntPtr, ownsHandle: bool) = ".ctor";
        }
    }
}
