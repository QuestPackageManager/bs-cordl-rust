use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ScriptableCullingParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ScriptableCullingParameters", feature = "UnityEngine+Rendering+ScriptableCullingParameters")]
    struct ScriptableCullingParameters {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::ScriptableCullingParameters>,
        }
        fields {
            pub m_LODParameters: crate::UnityEngine::Rendering::LODParameters,
            pub m_CullingPlanes: crate::UnityEngine::Rendering::ScriptableCullingParameters__m_CullingPlanes_e__FixedBuffer,
            pub m_CullingPlaneCount: i32,
            pub m_CullingMask: u32,
            pub m_SceneMask: u64,
            pub m_ViewID: u64,
            pub m_LayerFarCullDistances: crate::UnityEngine::Rendering::ScriptableCullingParameters__m_LayerFarCullDistances_e__FixedBuffer,
            pub m_LayerCull: i32,
            pub m_CullingMatrix: crate::UnityEngine::Matrix4x4,
            pub m_Origin: crate::UnityEngine::Vector3,
            pub m_ShadowDistance: f32,
            pub m_ShadowNearPlaneOffset: f32,
            pub m_CullingOptions: crate::UnityEngine::Rendering::CullingOptions,
            pub m_ReflectionProbeSortingCriteria: crate::UnityEngine::Rendering::ReflectionProbeSortingCriteria,
            pub m_CameraProperties: crate::UnityEngine::Rendering::CameraProperties,
            pub m_AccurateOcclusionThreshold: f32,
            pub m_MaximumPortalCullingJobs: i32,
            pub m_StereoViewMatrix: crate::UnityEngine::Matrix4x4,
            pub m_StereoProjectionMatrix: crate::UnityEngine::Matrix4x4,
            pub m_StereoSeparationDistance: f32,
            pub m_maximumVisibleLights: i32,
            pub m_ConservativeEnclosingSphere: bool,
            pub m_NumIterationsEnclosingSphere: i32,
        }
        consts {
            k_CullingJobCountLowerLimit: i32 = 1i32;
            k_CullingJobCountUpperLimit: i32 = 16i32;
            k_LayerCount: i32 = 32i32;
            k_MaximumCullingPlaneCount: i32 = 10i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ScriptableCullingParameters+_m_CullingPlanes_e__FixedBuffer")]
            pub _m_CullingPlanes_e__FixedBuffer = crate::UnityEngine::Rendering::ScriptableCullingParameters__m_CullingPlanes_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+ScriptableCullingParameters+_m_LayerFarCullDistances_e__FixedBuffer")]
            pub _m_LayerFarCullDistances_e__FixedBuffer = crate::UnityEngine::Rendering::ScriptableCullingParameters__m_LayerFarCullDistances_e__FixedBuffer;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ScriptableCullingParameters0(other: crate::UnityEngine::Rendering::ScriptableCullingParameters) -> bool = "Equals";
            inst fn GetCullingPlane(index: i32) -> crate::UnityEngine::Plane;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetLayerCullingDistance(layerIndex: i32) -> f32;
            inst fn SetCullingPlane(index: i32, plane: crate::UnityEngine::Plane);
            inst fn get_cullingOptions() -> crate::UnityEngine::Rendering::CullingOptions;
            inst fn get_cullingPlaneCount() -> i32;
            inst fn get_stereoProjectionMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn set_conservativeEnclosingSphere(value: bool);
            inst fn set_cullingMask(value: u32);
            inst fn set_cullingMatrix(value: crate::UnityEngine::Matrix4x4);
            inst fn set_cullingOptions(value: crate::UnityEngine::Rendering::CullingOptions);
            inst fn set_maximumVisibleLights(value: i32);
            inst fn set_numIterationsEnclosingSphere(value: i32);
            inst fn set_reflectionProbeSortingCriteria(value: crate::UnityEngine::Rendering::ReflectionProbeSortingCriteria);
            inst fn set_shadowDistance(value: f32);
            inst fn set_stereoProjectionMatrix(value: crate::UnityEngine::Matrix4x4);
            inst fn set_stereoSeparationDistance(value: f32);
            inst fn set_stereoViewMatrix(value: crate::UnityEngine::Matrix4x4);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ScriptableCullingParameters+_m_CullingPlanes_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ScriptableCullingParameters/<m_CullingPlanes>e__FixedBuffer", feature = "UnityEngine+Rendering+ScriptableCullingParameters+_m_CullingPlanes_e__FixedBuffer")]
    struct ScriptableCullingParameters__m_CullingPlanes_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<159, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ScriptableCullingParameters+_m_LayerFarCullDistances_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ScriptableCullingParameters/<m_LayerFarCullDistances>e__FixedBuffer", feature = "UnityEngine+Rendering+ScriptableCullingParameters+_m_LayerFarCullDistances_e__FixedBuffer")]
    struct ScriptableCullingParameters__m_LayerFarCullDistances_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<124, u8>,
        }
    }
}
