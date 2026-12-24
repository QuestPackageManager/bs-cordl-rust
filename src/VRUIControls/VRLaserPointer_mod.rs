use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRUIControls+VRLaserPointer")]
cordl_type! {
    #[il2cpp("VRUIControls", "VRLaserPointer", feature = "VRUIControls+VRLaserPointer")]
    class VRLaserPointer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _renderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
        }
        methods {
            ctor fn New();
            inst fn SetFadeDistance(distance: f32);
            inst fn SetLocalPosition(position: crate::UnityEngine::Vector3);
            inst fn SetLocalScale(scale: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
        }
    }
}
