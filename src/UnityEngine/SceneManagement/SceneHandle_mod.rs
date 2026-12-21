use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SceneManagement+SceneHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.SceneManagement", "SceneHandle", feature = "UnityEngine+SceneManagement+SceneHandle")]
    struct SceneHandle {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::SceneManagement::SceneHandle>,
        }
        fields {
            pub m_Value: crate::UnityEngine::EntityId,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SceneHandle1(other: crate::UnityEngine::SceneManagement::SceneHandle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: crate::UnityEngine::SceneManagement::SceneHandle, right: crate::UnityEngine::SceneManagement::SceneHandle) -> bool;
            static fn op_Implicit(handle: crate::UnityEngine::SceneManagement::SceneHandle) -> i32;
        }
    }
}
