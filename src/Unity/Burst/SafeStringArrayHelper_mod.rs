use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+SafeStringArrayHelper")]
cordl_type! {
    #[il2cpp("Unity.Burst", "SafeStringArrayHelper", feature = "Unity+Burst+SafeStringArrayHelper")]
    class SafeStringArrayHelper: __il::Il2CppObject {
        methods {
            static fn DeserialiseStringArraySafe(input: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn SerialiseStringArraySafe(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
