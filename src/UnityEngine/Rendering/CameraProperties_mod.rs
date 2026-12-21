use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CameraProperties")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraProperties", feature = "UnityEngine+Rendering+CameraProperties")]
    struct CameraProperties {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::CameraProperties>,
        }
        fields {
            pub screenRect: crate::UnityEngine::Rect,
            pub viewDir: crate::UnityEngine::Vector3,
            pub projectionNear: f32,
            pub projectionFar: f32,
            pub cameraNear: f32,
            pub cameraFar: f32,
            pub cameraAspect: f32,
            pub cameraToWorld: crate::UnityEngine::Matrix4x4,
            pub actualWorldToClip: crate::UnityEngine::Matrix4x4,
            pub cameraClipToWorld: crate::UnityEngine::Matrix4x4,
            pub cameraWorldToClip: crate::UnityEngine::Matrix4x4,
            pub implicitProjection: crate::UnityEngine::Matrix4x4,
            pub stereoWorldToClipLeft: crate::UnityEngine::Matrix4x4,
            pub stereoWorldToClipRight: crate::UnityEngine::Matrix4x4,
            pub worldToCamera: crate::UnityEngine::Matrix4x4,
            pub up: crate::UnityEngine::Vector3,
            pub right: crate::UnityEngine::Vector3,
            pub transformDirection: crate::UnityEngine::Vector3,
            pub cameraEuler: crate::UnityEngine::Vector3,
            pub velocity: crate::UnityEngine::Vector3,
            pub farPlaneWorldSpaceLength: f32,
            pub rendererCount: u32,
            pub m_ShadowCullPlanes: crate::UnityEngine::Rendering::CameraProperties__m_ShadowCullPlanes_e__FixedBuffer,
            pub m_CameraCullPlanes: crate::UnityEngine::Rendering::CameraProperties__m_CameraCullPlanes_e__FixedBuffer,
            pub baseFarDistance: f32,
            pub shadowCullCenter: crate::UnityEngine::Vector3,
            pub layerCullDistances: crate::UnityEngine::Rendering::CameraProperties__layerCullDistances_e__FixedBuffer,
            pub layerCullSpherical: i32,
            pub coreCameraValues: crate::UnityEngine::Rendering::CoreCameraValues,
            pub cameraType: u32,
            pub projectionIsOblique: i32,
            pub isImplicitProjectionMatrix: i32,
            pub useInteractiveLightBakingData: bool,
        }
        consts {
            k_NumLayers: i32 = 32i32;
            k_PlaneCount: i32 = 6i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+CameraProperties+_layerCullDistances_e__FixedBuffer")]
            pub _layerCullDistances_e__FixedBuffer = crate::UnityEngine::Rendering::CameraProperties__layerCullDistances_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+CameraProperties+_m_CameraCullPlanes_e__FixedBuffer")]
            pub _m_CameraCullPlanes_e__FixedBuffer = crate::UnityEngine::Rendering::CameraProperties__m_CameraCullPlanes_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+CameraProperties+_m_ShadowCullPlanes_e__FixedBuffer")]
            pub _m_ShadowCullPlanes_e__FixedBuffer = crate::UnityEngine::Rendering::CameraProperties__m_ShadowCullPlanes_e__FixedBuffer;
        }
        methods {
            inst fn Equals_CameraProperties0(other: crate::UnityEngine::Rendering::CameraProperties) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn GetCameraCullingPlane(index: i32) -> crate::UnityEngine::Plane;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetShadowCullingPlane(index: i32) -> crate::UnityEngine::Plane;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+CameraProperties+_layerCullDistances_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraProperties/<layerCullDistances>e__FixedBuffer", feature = "UnityEngine+Rendering+CameraProperties+_layerCullDistances_e__FixedBuffer")]
    struct CameraProperties__layerCullDistances_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<124, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+CameraProperties+_m_CameraCullPlanes_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraProperties/<m_CameraCullPlanes>e__FixedBuffer", feature = "UnityEngine+Rendering+CameraProperties+_m_CameraCullPlanes_e__FixedBuffer")]
    struct CameraProperties__m_CameraCullPlanes_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<95, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+CameraProperties+_m_ShadowCullPlanes_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraProperties/<m_ShadowCullPlanes>e__FixedBuffer", feature = "UnityEngine+Rendering+CameraProperties+_m_ShadowCullPlanes_e__FixedBuffer")]
    struct CameraProperties__m_ShadowCullPlanes_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<95, u8>,
        }
    }
}
