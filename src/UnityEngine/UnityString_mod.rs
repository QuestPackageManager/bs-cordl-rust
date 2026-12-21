use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UnityString")]
cordl_type! {
    #[il2cpp("UnityEngine", "UnityString", feature = "UnityEngine+UnityString")]
    class UnityString: __il::Il2CppObject {
        methods {
            static fn Format(fmt: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
