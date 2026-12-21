use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PlayerPrefs")]
cordl_type! {
    #[il2cpp("UnityEngine", "PlayerPrefs", feature = "UnityEngine+PlayerPrefs")]
    class PlayerPrefs: __il::Il2CppObject {
        methods {
            static fn DeleteKey(key: __il::Gc<__il::Il2CppString>);
            static fn DeleteKey_Injected(key: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetInt_Il2CppString1(key: __il::Gc<__il::Il2CppString>) -> i32 = "GetInt";
            static fn GetInt_Injected(key: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, defaultValue: i32) -> i32;
            static fn GetInt_i32_0(key: __il::Gc<__il::Il2CppString>, defaultValue: i32) -> i32 = "GetInt";
            static fn GetString_Il2CppString0(key: __il::Gc<__il::Il2CppString>, defaultValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetString";
            static fn GetString_Il2CppString1(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetString";
            static fn GetString_Injected(key: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, defaultValue: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn HasKey(key: __il::Gc<__il::Il2CppString>) -> bool;
            static fn HasKey_Injected(key: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            static fn Save();
            static fn SetInt(key: __il::Gc<__il::Il2CppString>, value: i32);
            static fn SetString(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            static fn TrySetInt(key: __il::Gc<__il::Il2CppString>, value: i32) -> bool;
            static fn TrySetInt_Injected(key: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, value: i32) -> bool;
            static fn TrySetSetString(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> bool;
            static fn TrySetSetString_Injected(key: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
        }
    }
}
