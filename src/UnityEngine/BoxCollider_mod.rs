use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BoxCollider")]
cordl_type! {
    #[il2cpp("UnityEngine", "BoxCollider", feature = "UnityEngine+BoxCollider")]
    class BoxCollider: crate::UnityEngine::Collider {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_center() -> crate::UnityEngine::Vector3;
            static fn get_center_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_extents() -> crate::UnityEngine::Vector3;
            inst fn get_size() -> crate::UnityEngine::Vector3;
            static fn get_size_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn set_center(value: crate::UnityEngine::Vector3);
            static fn set_center_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_extents(value: crate::UnityEngine::Vector3);
            inst fn set_size(value: crate::UnityEngine::Vector3);
            static fn set_size_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
        }
    }
}
