use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DelegateHashCodeUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DelegateHashCodeUtils", feature = "UnityEngine+Rendering+DelegateHashCodeUtils")]
    class DelegateHashCodeUtils: __il::Il2CppObject {
        methods {
            static fn ClearCache();
            static fn GetFuncHashCode(del: __il::Gc<crate::System::Delegate>) -> i32;
            static fn GetTotalCacheCount() -> i32;
        }
    }
}
