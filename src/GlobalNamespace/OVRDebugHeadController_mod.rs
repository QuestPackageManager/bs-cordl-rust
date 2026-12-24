use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRDebugHeadController")]
cordl_type! {
    #[il2cpp("", "OVRDebugHeadController", feature = "OVRDebugHeadController")]
    class OVRDebugHeadController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub AllowPitchLook: bool,
            pub AllowYawLook: bool,
            pub InvertPitch: bool,
            pub GamePad_PitchDegreesPerSec: f32,
            pub GamePad_YawDegreesPerSec: f32,
            pub AllowMovement: bool,
            pub ForwardSpeed: f32,
            pub StrafeSpeed: f32,
            pub CameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
