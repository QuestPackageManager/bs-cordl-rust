use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+InternedString")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "InternedString", feature = "UnityEngine+InputSystem+Utilities+InternedString")]
    struct InternedString {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::InputSystem::Utilities::InternedString>,
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Utilities::InternedString>,
        }
        fields {
            pub m_StringOriginalCase: __il::Gc<__il::Il2CppString>,
            pub m_StringLowerCase: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn CompareTo(other: crate::UnityEngine::InputSystem::Utilities::InternedString) -> i32;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InternedString1(other: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsEmpty() -> bool;
            inst fn ToLower() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(text: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_length() -> i32;
            static fn op_Equality_Il2CppString_InternedString2(a: __il::Gc<__il::Il2CppString>, b: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool = "op_Equality";
            static fn op_Equality_InternedString_Il2CppString1(a: crate::UnityEngine::InputSystem::Utilities::InternedString, b: __il::Gc<__il::Il2CppString>) -> bool = "op_Equality";
            static fn op_Equality_InternedString_InternedString0(a: crate::UnityEngine::InputSystem::Utilities::InternedString, b: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool = "op_Equality";
            static fn op_GreaterThan(left: crate::UnityEngine::InputSystem::Utilities::InternedString, right: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool;
            static fn op_Implicit(str: crate::UnityEngine::InputSystem::Utilities::InternedString) -> __il::Gc<__il::Il2CppString>;
            static fn op_Inequality_Il2CppString_InternedString2(a: __il::Gc<__il::Il2CppString>, b: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool = "op_Inequality";
            static fn op_Inequality_InternedString_Il2CppString1(a: crate::UnityEngine::InputSystem::Utilities::InternedString, b: __il::Gc<__il::Il2CppString>) -> bool = "op_Inequality";
            static fn op_Inequality_InternedString_InternedString0(a: crate::UnityEngine::InputSystem::Utilities::InternedString, b: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool = "op_Inequality";
            static fn op_LessThan(left: crate::UnityEngine::InputSystem::Utilities::InternedString, right: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool;
        }
    }
}
