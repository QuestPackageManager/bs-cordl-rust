use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Microsoft+Win32+Win32Native")]
cordl_type! {
    #[il2cpp("Microsoft.Win32", "Win32Native", feature = "Microsoft+Win32+Win32Native")]
    class Win32Native: __il::Il2CppObject {
        methods {
            static fn GetMessage(hr: i32) -> __il::Gc<__il::Il2CppString>;
            static fn MakeHRFromErrorCode(errorCode: i32) -> i32;
        }
    }
}
