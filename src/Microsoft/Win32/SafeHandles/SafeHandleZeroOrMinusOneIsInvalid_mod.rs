use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Microsoft+Win32+SafeHandles+SafeHandleZeroOrMinusOneIsInvalid")]
cordl_type! {
    #[il2cpp("Microsoft.Win32.SafeHandles", "SafeHandleZeroOrMinusOneIsInvalid", feature = "Microsoft+Win32+SafeHandles+SafeHandleZeroOrMinusOneIsInvalid")]
    class SafeHandleZeroOrMinusOneIsInvalid: crate::System::Runtime::InteropServices::SafeHandle, contract = SafeHandleZeroOrMinusOneIsInvalid_Methods {
        methods {
            ctor fn New(ownsHandle: bool);
            inst fn _ctor(ownsHandle: bool) = ".ctor";
            virtual(5) fn get_IsInvalid() -> bool;
        }
    }
}
