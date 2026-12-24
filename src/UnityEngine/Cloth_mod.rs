use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Cloth")]
cordl_type! {
    #[il2cpp("UnityEngine", "Cloth", feature = "UnityEngine+Cloth")]
    class Cloth: crate::UnityEngine::Component, marker = UnityObject {
        fields {
            pub _useContinuousCollision_k__BackingField: f32,
            pub _selfCollision_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_externalAcceleration(value: crate::UnityEngine::Vector3);
            static fn set_externalAcceleration_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
        }
    }
}
