use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Microsoft+Win32+SafeHandles+SafeWaitHandle")]
cordl_type! {
    #[il2cpp("Microsoft.Win32.SafeHandles", "SafeWaitHandle", feature = "Microsoft+Win32+SafeHandles+SafeWaitHandle")]
    class SafeWaitHandle: crate::Microsoft::Win32::SafeHandles::SafeHandleZeroOrMinusOneIsInvalid {
        methods {
            ctor fn New(existingHandle: crate::System::IntPtr, ownsHandle: bool);
            virtual(7) fn ReleaseHandle() -> bool;
            inst fn _ctor(existingHandle: crate::System::IntPtr, ownsHandle: bool) = ".ctor";
        }
    }
}
