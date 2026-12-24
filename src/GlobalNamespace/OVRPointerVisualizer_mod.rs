use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRPointerVisualizer")]
cordl_type! {
    #[il2cpp("", "OVRPointerVisualizer", feature = "OVRPointerVisualizer")]
    class OVRPointerVisualizer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub rayTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub linePointer: __il::Gc<crate::UnityEngine::LineRenderer>,
            pub rayDrawDistance: f32,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
