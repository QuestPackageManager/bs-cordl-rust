use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSpectatorModeDomeTest")]
cordl_type! {
    #[il2cpp("", "OVRSpectatorModeDomeTest", feature = "OVRSpectatorModeDomeTest")]
    class OVRSpectatorModeDomeTest: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub inited: bool,
            pub defaultExternalCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub defaultFov: crate::GlobalNamespace::OVRPlugin_Fovf,
            pub SpectatorAnchor: __il::Gc<crate::UnityEngine::Transform>,
            pub Head: __il::Gc<crate::UnityEngine::Transform>,
            pub camMode: crate::GlobalNamespace::OVRPlugin_Media_PlatformCameraMode,
            pub readyToSwitch: bool,
            pub SpectatorCamera: __il::Gc<crate::UnityEngine::Transform>,
            pub distance: f32,
            pub elevation: f32,
            pub polar: f32,
        }
        consts {
            distance_far: f32 = 1.2f32;
            distance_near: f32 = 0.5f32;
            elevationLimit: f32 = 30f32;
        }
        methods {
            inst fn Awake();
            inst fn Initialize();
            ctor fn New();
            inst fn OnApplicationPause();
            inst fn OnApplicationQuit();
            inst fn SpectatorCameraDomePosition(spectatorAnchorPosition: crate::UnityEngine::Vector3, d: f32, e: f32, p: f32) -> crate::UnityEngine::Vector3;
            inst fn Start();
            inst fn TimerCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Update();
            inst fn UpdateDefaultExternalCamera();
            inst fn UpdateSpectatorCameraStatus();
            inst fn _ctor() = ".ctor";
        }
    }
}
