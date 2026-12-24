use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRControllerDrivenHandPosesSample")]
cordl_type! {
    #[il2cpp("", "OVRControllerDrivenHandPosesSample", feature = "OVRControllerDrivenHandPosesSample")]
    class OVRControllerDrivenHandPosesSample: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub buttonOff: __il::Gc<crate::UnityEngine::UI::Button>,
            pub buttonConforming: __il::Gc<crate::UnityEngine::UI::Button>,
            pub buttonNatural: __il::Gc<crate::UnityEngine::UI::Button>,
            pub cameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn SetControllerDrivenHandPosesTypeToControllerConforming();
            inst fn SetControllerDrivenHandPosesTypeToNatural();
            inst fn SetControllerDrivenHandPosesTypeToNone();
            inst fn _ctor() = ".ctor";
        }
    }
}
