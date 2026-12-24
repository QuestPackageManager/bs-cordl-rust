use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+EnvironmentDepth+EnvironmentDepthManager")]
cordl_type! {
    #[il2cpp("Meta.XR.EnvironmentDepth", "EnvironmentDepthManager", feature = "Meta+XR+EnvironmentDepth+EnvironmentDepthManager")]
    class EnvironmentDepthManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _occlusionShadersMode: crate::Meta::XR::EnvironmentDepth::OcclusionShadersMode,
            pub _removeHands: bool,
            pub CustomTrackingSpace: __il::Gc<crate::UnityEngine::Transform>,
            pub _MaskMeshFilters_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MeshFilter>>>,
            pub _isCameraRigCached: bool,
            pub _cameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub _hasPermission: bool,
            pub _preprocessMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _preprocessTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _preprocessRenderTargetSetup: crate::UnityEngine::RenderTargetSetup,
            pub onDepthTextureUpdate: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub frameDescriptors: __il::Gc<__il::Il2CppArray<crate::Meta::XR::EnvironmentDepth::DepthFrameDesc>>,
            pub _maskBias: f32,
            pub _mask: __il::Gc<crate::Meta::XR::EnvironmentDepth::EnvironmentDepthManager_Mask>,
            pub _IsDepthAvailable_k__BackingField: bool,
            pub _reprojectionMatrices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
        }
        consts {
            HardOcclusionKeyword: &'static str = "HARD_OCCLUSION";
            SoftOcclusionKeyword: &'static str = "SOFT_OCCLUSION";
            numViews: i32 = 2i32;
        }
        types {
            #[cfg(feature = "Meta+XR+EnvironmentDepth+EnvironmentDepthManager+Mask")]
            pub Mask = crate::Meta::XR::EnvironmentDepth::EnvironmentDepthManager_Mask;
        }
        methods {
            inst fn Awake();
            inst fn CacheCameraRig();
            static fn CreateProvider() -> __il::Gc<crate::Meta::XR::EnvironmentDepth::IDepthProvider>;
            inst fn GetTrackingSpaceWorldToLocalMatrix() -> crate::UnityEngine::Matrix4x4;
            static fn Log(_cordl_type: crate::UnityEngine::LogType, msg: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OnBeforeRender();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn PreprocessDepthTexture(depthTexture: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn ResetDepthTextureIfAvailable();
            static fn SetOcclusionShaderKeywords(mode: crate::Meta::XR::EnvironmentDepth::OcclusionShadersMode);
            inst fn TryFetchDepthTexture(trackingSpaceWorldToLocal: crate::UnityEngine::Matrix4x4);
            inst fn _ctor() = ".ctor";
            inst fn add_onDepthTextureUpdate(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::RenderTexture>>>);
            inst fn get_IsDepthAvailable() -> bool;
            static fn get_IsSupported() -> bool;
            inst fn get_MaskBias() -> f32;
            inst fn get_MaskMeshFilters() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MeshFilter>>>;
            inst fn get_OcclusionShadersMode() -> crate::Meta::XR::EnvironmentDepth::OcclusionShadersMode;
            inst fn get_RemoveHands() -> bool;
            static fn get_provider() -> __il::Gc<crate::Meta::XR::EnvironmentDepth::IDepthProvider>;
            inst fn remove_onDepthTextureUpdate(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::RenderTexture>>>);
            inst fn set_IsDepthAvailable(value: bool);
            inst fn set_MaskBias(value: f32);
            inst fn set_MaskMeshFilters(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MeshFilter>>>);
            inst fn set_OcclusionShadersMode(value: crate::Meta::XR::EnvironmentDepth::OcclusionShadersMode);
            inst fn set_RemoveHands(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+EnvironmentDepth+EnvironmentDepthManager+Mask")]
cordl_type! {
    #[il2cpp("Meta.XR.EnvironmentDepth", "EnvironmentDepthManager/Mask", feature = "Meta+XR+EnvironmentDepth+EnvironmentDepthManager+Mask")]
    class EnvironmentDepthManager_Mask: __il::Il2CppObject {
        fields {
            pub _maskMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _maskDepthRt: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _maskedDepthTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _maskCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub _mvpMatrices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
        }
        methods {
            inst fn ApplyMask(depthTexture: __il::Gc<crate::UnityEngine::RenderTexture>, meshFilters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MeshFilter>>>, trackingSpaceWorldToLocal: crate::UnityEngine::Matrix4x4, frameDescriptors: __il::Gc<__il::Il2CppArray<crate::Meta::XR::EnvironmentDepth::DepthFrameDesc>>) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn Dispose();
            ctor fn New(width: i32, height: i32, bias: f32);
            inst fn _ctor(width: i32, height: i32, bias: f32) = ".ctor";
        }
    }
}
