use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirrorRendererSO")]
cordl_type! {
    #[il2cpp("", "MirrorRendererSO", feature = "MirrorRendererSO")]
    class MirrorRendererSO: crate::GlobalNamespace::PersistentScriptableObject {
        fields {
            pub _reflectLayers: crate::UnityEngine::LayerMask,
            pub _stereoTextureWidth: i32,
            pub _stereoTextureHeight: i32,
            pub _monoTextureWidth: i32,
            pub _monoTextureHeight: i32,
            pub _maxAntiAliasing: i32,
            pub _disableDepthTexture: bool,
            pub _enableBloomPrePass: bool,
            pub _bloomPrePassRenderer: __il::Gc<crate::GlobalNamespace::BloomPrePassRendererSO>,
            pub _bloomPrePassEffect: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>,
            pub _clearDepthShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _bloomPrePassRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _mirrorCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub _antialiasing: i32,
            pub _renderTextures: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::MirrorRendererSO_CameraTransformData, __il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub kLeftRect: crate::UnityEngine::Rect,
            pub kRightRect: crate::UnityEngine::Rect,
            pub kFullRect: crate::UnityEngine::Rect,
        }
        consts {
            kWaterLayer: i32 = 4i32;
        }
        types {
            #[cfg(feature = "MirrorRendererSO+CameraTransformData")]
            pub CameraTransformData = crate::GlobalNamespace::MirrorRendererSO_CameraTransformData;
        }
        methods {
            inst fn Awake();
            static fn CalculateReflectionMatrix(plane: crate::UnityEngine::Vector4) -> crate::UnityEngine::Matrix4x4;
            static fn CameraSpacePlane(worldToCameraMatrix: crate::UnityEngine::Matrix4x4, pos: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector4;
            inst fn CreateOrUpdateMirrorCamera(currentCamera: __il::Gc<crate::UnityEngine::Camera>, renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn Init(reflectLayers: crate::UnityEngine::LayerMask, stereoTextureWidth: i32, stereoTextureHeight: i32, monoTextureWidth: i32, monoTextureHeight: i32, maxAntiAliasing: i32, enableBloomPrePass: bool);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnValidate();
            static fn Plane(pos: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector4;
            inst fn PrepareForNextFrame();
            inst fn RenderMirror(camPosition: crate::UnityEngine::Vector3, camRotation: crate::UnityEngine::Quaternion, camProjectionMatrix: crate::UnityEngine::Matrix4x4, screenRect: crate::UnityEngine::Rect, reclectionPlanePos: crate::UnityEngine::Vector3, reflectionPlaneNormal: crate::UnityEngine::Vector3);
            inst fn RenderMirrorTexture(currentCamera: __il::Gc<crate::UnityEngine::Camera>, reflectionPlanePos: crate::UnityEngine::Vector3, reflectionPlaneNormal: crate::UnityEngine::Vector3) -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn ValidateParams();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MirrorRendererSO+CameraTransformData")]
cordl_type! {
    #[il2cpp("", "MirrorRendererSO/CameraTransformData", feature = "MirrorRendererSO+CameraTransformData")]
    struct MirrorRendererSO_CameraTransformData {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::MirrorRendererSO_CameraTransformData>,
        }
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub rotation: crate::UnityEngine::Quaternion,
            pub fov: f32,
            pub stereoEnabled: bool,
            pub reflectionPlane: crate::UnityEngine::Plane,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_MirrorRendererSO_CameraTransformData0(other: crate::GlobalNamespace::MirrorRendererSO_CameraTransformData) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Equality(left: crate::GlobalNamespace::MirrorRendererSO_CameraTransformData, right: crate::GlobalNamespace::MirrorRendererSO_CameraTransformData) -> bool;
            static fn op_Inequality(left: crate::GlobalNamespace::MirrorRendererSO_CameraTransformData, right: crate::GlobalNamespace::MirrorRendererSO_CameraTransformData) -> bool;
        }
    }
}
