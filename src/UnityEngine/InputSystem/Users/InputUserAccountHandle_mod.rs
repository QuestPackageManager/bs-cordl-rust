use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUserAccountHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUserAccountHandle", feature = "UnityEngine+InputSystem+Users+InputUserAccountHandle")]
    struct InputUserAccountHandle {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Users::InputUserAccountHandle>,
        }
        fields {
            pub m_ApiName: __il::Gc<__il::Il2CppString>,
            pub m_Handle: u64,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputUserAccountHandle0(other: crate::UnityEngine::InputSystem::Users::InputUserAccountHandle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(apiName: __il::Gc<__il::Il2CppString>, handle: u64) = ".ctor";
            inst fn get_apiName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_handle() -> u64;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::Users::InputUserAccountHandle, right: crate::UnityEngine::InputSystem::Users::InputUserAccountHandle) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::Users::InputUserAccountHandle, right: crate::UnityEngine::InputSystem::Users::InputUserAccountHandle) -> bool;
        }
    }
}
