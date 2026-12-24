use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DisallowGPUDrivenRendering")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DisallowGPUDrivenRendering", feature = "UnityEngine+Rendering+DisallowGPUDrivenRendering")]
    class DisallowGPUDrivenRendering: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_AppliedRecursively: bool,
            pub m_applyToChildrenRecursively: bool,
        }
        methods {
            static fn AllowGPUDrivenRendering(transform: __il::Gc<crate::UnityEngine::Transform>, allow: bool);
            static fn AllowGPUDrivenRenderingRecursively(transform: __il::Gc<crate::UnityEngine::Transform>, allow: bool);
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
