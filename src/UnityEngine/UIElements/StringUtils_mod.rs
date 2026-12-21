use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StringUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StringUtils", feature = "UnityEngine+UIElements+StringUtils")]
    class StringUtils: __il::Il2CppObject {
        methods {
            static fn StartsWith(originalString: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
