use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlaybackRenderer")]
cordl_type! {
    #[il2cpp("", "PlaybackRenderer", feature = "PlaybackRenderer")]
    class PlaybackRenderer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub texturesReadyEvent: __il::Gc<crate::System::Action>,
            pub _clearBackgroundShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _isSetup: bool,
            pub _hmd: __il::Gc<crate::UnityEngine::Transform>,
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _cameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingData_ExternalCameraCalibration>,
            pub _clipQuad: __il::Gc<crate::UnityEngine::GameObject>,
            pub _clipMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _screenshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>>>,
        }
        types {
            #[cfg(feature = "PlaybackRenderer+PlaybackScreenshot")]
            pub PlaybackScreenshot = crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot;
        }
        methods {
            inst fn CreateClipQuad();
            inst fn CreateTextures(width: i32, height: i32);
            inst fn GetDistanceToHMD() -> f32;
            inst fn InitCamera(camera: __il::Gc<crate::UnityEngine::Camera>, cameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingData_ExternalCameraCalibration>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OrientClipQuad();
            inst fn RenderBackground(screenshot: __il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>);
            inst fn RenderForeground(screenshot: __il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>);
            inst fn Setup(hmdCamera: __il::Gc<crate::UnityEngine::Camera>, camera: __il::Gc<crate::UnityEngine::Camera>, cameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingData_ExternalCameraCalibration>, textureWidth: i32, textureHeight: i32, screenshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>>>);
            inst fn _ctor() = ".ctor";
            inst fn add_texturesReadyEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_screenshots() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>>>;
            inst fn remove_texturesReadyEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_PlaybackRenderer+PlaybackScreenshot")]
cordl_type! {
    #[il2cpp("", "PlaybackRenderer/PlaybackScreenshot", feature = "PlaybackRenderer+PlaybackScreenshot")]
    class PlaybackRenderer_PlaybackScreenshot: __il::Il2CppObject {
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _layerMask: crate::UnityEngine::LayerMask,
            pub _type: crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot_Type,
            pub _texture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _path: __il::Gc<__il::Il2CppString>,
            pub _backgroundColor: crate::UnityEngine::Color,
        }
        types {
            #[cfg(feature = "PlaybackRenderer+PlaybackScreenshot+Type")]
            pub Type = crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot_Type;
        }
        methods {
            inst fn CreateTexture(width: i32, height: i32);
            ctor fn New(name: __il::Gc<__il::Il2CppString>, layerMask: crate::UnityEngine::LayerMask, _cordl_type: crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot_Type, backgroundColor: crate::UnityEngine::Color);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, layerMask: crate::UnityEngine::LayerMask, _cordl_type: crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot_Type, backgroundColor: crate::UnityEngine::Color) = ".ctor";
            inst fn get_backgroundColor() -> crate::UnityEngine::Color;
            inst fn get_layerMask() -> crate::UnityEngine::LayerMask;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_texture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn get_type() -> crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot_Type;
            inst fn set_path(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_PlaybackRenderer+PlaybackScreenshot+Type")]
cordl_type! {
    #[il2cpp("", "PlaybackRenderer/PlaybackScreenshot/Type")]
    enum PlaybackRenderer_PlaybackScreenshot_Type: i32 {
        Background = 2i32,
        Foreground = 1i32,
    }
}
