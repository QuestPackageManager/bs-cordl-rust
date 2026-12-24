use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DisallowSmallMeshCulling")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DisallowSmallMeshCulling", feature = "UnityEngine+Rendering+DisallowSmallMeshCulling")]
    class DisallowSmallMeshCulling: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_AppliedRecursively: bool,
            pub m_applyToChildrenRecursively: bool,
        }
        methods {
            static fn AllowSmallMeshCulling(transform: __il::Gc<crate::UnityEngine::Transform>, allow: bool);
            static fn AllowSmallMeshCullingRecursively(transform: __il::Gc<crate::UnityEngine::Transform>, allow: bool);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
            inst fn get_applyToChildrenRecursively() -> bool;
            inst fn set_applyToChildrenRecursively(value: bool);
        }
    }
}
