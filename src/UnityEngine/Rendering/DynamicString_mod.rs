use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DynamicString")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DynamicString", feature = "UnityEngine+Rendering+DynamicString")]
    class DynamicString: crate::UnityEngine::Rendering::DynamicArray_1<__il::Il2CppChar> {
        methods {
            inst fn Append_DynamicString1(s: __il::Gc<crate::UnityEngine::Rendering::DynamicString>) = "Append";
            inst fn Append_Il2CppString0(s: __il::Gc<__il::Il2CppString>) = "Append";
            ctor fn New_0();
            ctor fn New_Il2CppString1(s: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_2(capacity: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(s: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_2(capacity: i32) = ".ctor";
        }
    }
}
