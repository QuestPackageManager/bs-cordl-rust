use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSceneSampleController")]
cordl_type! {
    #[il2cpp("", "OVRSceneSampleController", feature = "OVRSceneSampleController")]
    class OVRSceneSampleController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub quitKey: crate::UnityEngine::KeyCode,
            pub fadeInTexture: __il::Gc<crate::UnityEngine::Texture>,
            pub speedRotationIncrement: f32,
            pub playerController: __il::Gc<crate::GlobalNamespace::OVRPlayerController>,
            pub cameraController: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub layerName: __il::Gc<__il::Il2CppString>,
            pub visionMode: bool,
            pub gridCube: __il::Gc<crate::GlobalNamespace::OVRGridCube>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn UpdateRecenterPose();
            inst fn UpdateSpeedAndRotationScaleMultiplier();
            inst fn UpdateVisionMode();
            inst fn _ctor() = ".ctor";
        }
    }
}
