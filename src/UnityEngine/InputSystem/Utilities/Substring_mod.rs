use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+Substring")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "Substring", feature = "UnityEngine+InputSystem+Utilities+Substring")]
    struct Substring {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::InputSystem::Utilities::Substring>,
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Utilities::Substring>,
        }
        fields {
            pub m_String: __il::Gc<__il::Il2CppString>,
            pub m_Index: i32,
            pub m_Length: i32,
        }
        methods {
            static fn Compare(left: crate::UnityEngine::InputSystem::Utilities::Substring, right: crate::UnityEngine::InputSystem::Utilities::Substring, comparison: crate::System::StringComparison) -> i32;
            inst fn CompareTo(other: crate::UnityEngine::InputSystem::Utilities::Substring) -> i32;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Il2CppString1(other: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            inst fn Equals_InternedString3(other: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool = "Equals";
            inst fn Equals_Substring2(other: crate::UnityEngine::InputSystem::Utilities::Substring) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn StartsWith(str: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Substr(index: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppString0(str: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_2(str: __il::Gc<__il::Il2CppString>, index: i32) = ".ctor";
            inst fn _ctor_i32_i32_1(str: __il::Gc<__il::Il2CppString>, index: i32, length: i32) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Il2CppChar;
            inst fn get_index() -> i32;
            inst fn get_isEmpty() -> bool;
            inst fn get_length() -> i32;
            static fn op_Equality_InternedString_Substring2(a: crate::UnityEngine::InputSystem::Utilities::InternedString, b: crate::UnityEngine::InputSystem::Utilities::Substring) -> bool = "op_Equality";
            static fn op_Equality_Substring_InternedString1(a: crate::UnityEngine::InputSystem::Utilities::Substring, b: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool = "op_Equality";
            static fn op_Equality_Substring_Substring0(a: crate::UnityEngine::InputSystem::Utilities::Substring, b: crate::UnityEngine::InputSystem::Utilities::Substring) -> bool = "op_Equality";
            static fn op_Implicit(s: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Utilities::Substring;
            static fn op_Inequality_InternedString_Substring2(a: crate::UnityEngine::InputSystem::Utilities::InternedString, b: crate::UnityEngine::InputSystem::Utilities::Substring) -> bool = "op_Inequality";
            static fn op_Inequality_Substring_InternedString1(a: crate::UnityEngine::InputSystem::Utilities::Substring, b: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool = "op_Inequality";
            static fn op_Inequality_Substring_Substring0(a: crate::UnityEngine::InputSystem::Utilities::Substring, b: crate::UnityEngine::InputSystem::Utilities::Substring) -> bool = "op_Inequality";
        }
    }
}
