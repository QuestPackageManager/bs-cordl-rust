use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+InstantiationParameters"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "InstantiationParameters", feature = "UnityEngine+ResourceManagement+ResourceProviders+InstantiationParameters")]
    struct InstantiationParameters {
        fields {
            pub m_Position: crate::UnityEngine::Vector3,
            pub m_Rotation: crate::UnityEngine::Quaternion,
            pub m_Parent: __il::Gc<crate::UnityEngine::Transform>,
            pub m_InstantiateInWorldPosition: bool,
            pub m_SetPositionRotation: bool,
        }
        methods {
            inst fn Instantiate<TObject>(source: TObject) -> TObject;
            inst fn _ctor_Transform__cordl_bool0(parent: __il::Gc<crate::UnityEngine::Transform>, instantiateInWorldSpace: bool) = ".ctor";
            inst fn _ctor_Vector3_Quaternion_Transform1(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parent: __il::Gc<crate::UnityEngine::Transform>) = ".ctor";
            inst fn get_InstantiateInWorldPosition() -> bool;
            inst fn get_Parent() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_Position() -> crate::UnityEngine::Vector3;
            inst fn get_Rotation() -> crate::UnityEngine::Quaternion;
            inst fn get_SetPositionRotation() -> bool;
        }
    }
}
