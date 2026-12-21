use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Microsoft+Win32+SafeHandles+SafeHandleCache_1")]
cordl_type! {
    #[il2cpp("Microsoft.Win32.SafeHandles", "SafeHandleCache`1", feature = "Microsoft+Win32+SafeHandles+SafeHandleCache_1")]
    class SafeHandleCache_1<T>: __il::Il2CppObject {
        methods {
            static fn IsCachedInvalidHandle(handle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>) -> bool;
        }
    }
}
