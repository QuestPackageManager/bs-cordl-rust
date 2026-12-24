use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SmoothCamera")]
cordl_type! {
    #[il2cpp("", "SmoothCamera", feature = "SmoothCamera")]
    class SmoothCamera: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _mainCamera: __il::Gc<crate::GlobalNamespace::MainCamera>,
            pub _thirdPersonPosition: crate::UnityEngine::Vector3,
            pub _thirdPersonEulerAngles: crate::UnityEngine::Vector3,
            pub _thirdPersonEnabled: bool,
            pub _rotationSmooth: f32,
            pub _positionSmooth: f32,
            pub _fieldOfView: f32,
            pub _xrDisplaySubsystem: __il::Gc<__il::Il2CppObject>,
            pub _xrOriginalMirrorViewBlitMode: i32,
        }
        methods {
            inst fn ApplyMainCameraParameters();
            inst fn Init(fieldOfView: f32, positionSmooth: f32, rotationSmooth: f32, thirdPersonEnabled: bool, thirdPersonPosition: crate::UnityEngine::Vector3, thirdPersonEulerAngles: crate::UnityEngine::Vector3);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
