use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Microsoft+Win32+SafeHandles+SafeFileHandle")]
cordl_type! {
    #[il2cpp("Microsoft.Win32.SafeHandles", "SafeFileHandle", feature = "Microsoft+Win32+SafeHandles+SafeFileHandle")]
    class SafeFileHandle: crate::Microsoft::Win32::SafeHandles::SafeHandleZeroOrMinusOneIsInvalid {
        methods {
            ctor fn New(preexistingHandle: crate::System::IntPtr, ownsHandle: bool);
            virtual(7) fn ReleaseHandle() -> bool;
            inst fn _ctor(preexistingHandle: crate::System::IntPtr, ownsHandle: bool) = ".ctor";
        }
    }
}
