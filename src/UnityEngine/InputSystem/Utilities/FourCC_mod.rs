use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+FourCC")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "FourCC", feature = "UnityEngine+InputSystem+Utilities+FourCC")]
    struct FourCC {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Utilities::FourCC>,
        }
        fields {
            pub m_Code: i32,
        }
        methods {
            inst fn Equals_FourCC0(other: crate::UnityEngine::InputSystem::Utilities::FourCC) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn FromInt32(i: i32) -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            virtual(2) fn GetHashCode() -> i32;
            static fn ToInt32(fourCC: crate::UnityEngine::InputSystem::Utilities::FourCC) -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppChar_Il2CppChar_Il2CppChar_Il2CppChar1(a: __il::Il2CppChar, b: __il::Il2CppChar, c: __il::Il2CppChar, d: __il::Il2CppChar) = ".ctor";
            inst fn _ctor_Il2CppString2(str: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_0(code: i32) = ".ctor";
            static fn op_Equality(left: crate::UnityEngine::InputSystem::Utilities::FourCC, right: crate::UnityEngine::InputSystem::Utilities::FourCC) -> bool;
            static fn op_Implicit_FourCC0(fourCC: crate::UnityEngine::InputSystem::Utilities::FourCC) -> i32 = "op_Implicit";
            static fn op_Implicit_i32_1(i: i32) -> crate::UnityEngine::InputSystem::Utilities::FourCC = "op_Implicit";
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::Utilities::FourCC, right: crate::UnityEngine::InputSystem::Utilities::FourCC) -> bool;
        }
    }
}
