use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMixedRealityCaptureTest")]
cordl_type! {
    #[il2cpp("", "OVRMixedRealityCaptureTest", feature = "OVRMixedRealityCaptureTest")]
    class OVRMixedRealityCaptureTest: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub inited: bool,
            pub currentMode: crate::GlobalNamespace::OVRMixedRealityCaptureTest_CameraMode,
            pub defaultExternalCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub defaultFov: crate::GlobalNamespace::OVRPlugin_Fovf,
        }
        types {
            #[cfg(feature = "OVRMixedRealityCaptureTest+CameraMode")]
            pub CameraMode = crate::GlobalNamespace::OVRMixedRealityCaptureTest_CameraMode;
        }
        methods {
            inst fn Initialize();
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn UpdateDefaultExternalCamera();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRMixedRealityCaptureTest+CameraMode")]
cordl_type! {
    #[il2cpp("", "OVRMixedRealityCaptureTest/CameraMode")]
    enum OVRMixedRealityCaptureTest_CameraMode: i32 {
        Normal = 0i32,
        OverrideFov = 1i32,
        ThirdPerson = 2i32,
    }
}
