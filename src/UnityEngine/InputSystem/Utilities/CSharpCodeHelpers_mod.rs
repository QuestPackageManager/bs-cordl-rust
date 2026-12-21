use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+CSharpCodeHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "CSharpCodeHelpers", feature = "UnityEngine+InputSystem+Utilities+CSharpCodeHelpers")]
    class CSharpCodeHelpers: __il::Il2CppObject {
        methods {
            static fn IsEmptyOrProperIdentifier(name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsEmptyOrProperNamespaceName(name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsProperIdentifier(name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn MakeIdentifier(name: __il::Gc<__il::Il2CppString>, suffix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn MakeTypeName(name: __il::Gc<__il::Il2CppString>, suffix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
