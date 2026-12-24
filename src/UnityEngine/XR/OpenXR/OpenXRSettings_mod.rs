use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRSettings", feature = "UnityEngine+XR+OpenXR+OpenXRSettings")]
    class OpenXRSettings: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub features: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature>>>,
            pub customLoaderName: __il::Gc<__il::Il2CppString>,
            pub m_eyeTrackingQuestPermissionsToRequest: __il::Gc<__il::Il2CppString>,
            pub m_eyeTrackingAndroidXRPermissionsToRequest: __il::Gc<__il::Il2CppString>,
            pub m_renderMode: crate::UnityEngine::XR::OpenXR::OpenXRSettings_RenderMode,
            pub m_latencyOptimization: crate::UnityEngine::XR::OpenXR::OpenXRSettings_LatencyOptimization,
            pub m_autoColorSubmissionMode: bool,
            pub m_colorSubmissionModes: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRSettings_ColorSubmissionModeList>,
            pub m_depthSubmissionMode: crate::UnityEngine::XR::OpenXR::OpenXRSettings_DepthSubmissionMode,
            pub m_spacewarpMotionVectorTextureFormat: crate::UnityEngine::XR::OpenXR::OpenXRSettings_SpaceWarpMotionVectorTextureFormat,
            pub m_optimizeBufferDiscards: bool,
            pub m_symmetricProjection: bool,
            pub m_optimizeMultiviewRenderRegions: bool,
            pub m_multiviewRenderRegionsOptimizationMode: crate::UnityEngine::XR::OpenXR::OpenXRSettings_MultiviewRenderRegionsOptimizationMode,
            pub m_hasMigratedMultiviewRenderRegionSetting: bool,
            pub m_foveatedRenderingApi: crate::UnityEngine::XR::OpenXR::OpenXRSettings_BackendFovationApi,
            pub m_useOpenXRPredictedTime: bool,
        }
        consts {
            LibraryName: &'static str = "UnityOpenXR";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRSettings+BackendFovationApi")]
            pub BackendFovationApi = crate::UnityEngine::XR::OpenXR::OpenXRSettings_BackendFovationApi;
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRSettings+ColorSubmissionModeGroup")]
            pub ColorSubmissionModeGroup = crate::UnityEngine::XR::OpenXR::OpenXRSettings_ColorSubmissionModeGroup;
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRSettings+ColorSubmissionModeList")]
            pub ColorSubmissionModeList = crate::UnityEngine::XR::OpenXR::OpenXRSettings_ColorSubmissionModeList;
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRSettings+DepthSubmissionMode")]
            pub DepthSubmissionMode = crate::UnityEngine::XR::OpenXR::OpenXRSettings_DepthSubmissionMode;
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRSettings+LatencyOptimization")]
            pub LatencyOptimization = crate::UnityEngine::XR::OpenXR::OpenXRSettings_LatencyOptimization;
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRSettings+MultiviewRenderRegionsOptimizationMode")]
            pub MultiviewRenderRegionsOptimizationMode = crate::UnityEngine::XR::OpenXR::OpenXRSettings_MultiviewRenderRegionsOptimizationMode;
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRSettings+RenderMode")]
            pub RenderMode = crate::UnityEngine::XR::OpenXR::OpenXRSettings_RenderMode;
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRSettings+SpaceWarpMotionVectorTextureFormat")]
            pub SpaceWarpMotionVectorTextureFormat = crate::UnityEngine::XR::OpenXR::OpenXRSettings_SpaceWarpMotionVectorTextureFormat;
        }
        methods {
            inst fn ApplyPermissionSettings();
            inst fn ApplyRenderSettings();
            inst fn ApplySettings(logSettings: bool);
            inst fn Awake();
            inst fn GetFeature_0<TFeature>() -> TFeature = "GetFeature";
            inst fn GetFeature_Type1(featureType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature> = "GetFeature";
            inst fn GetFeatures_0<TFeature>() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature>>> = "GetFeatures";
            inst fn GetFeatures_4() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature>>> = "GetFeatures";
            inst fn GetFeatures_List_1_2<TFeature>(featuresOut: __il::Gc<crate::System::Collections::Generic::List_1<TFeature>>) -> i32 = "GetFeatures";
            inst fn GetFeatures_List_1_5(featuresOut: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature>>>) -> i32 = "GetFeatures";
            inst fn GetFeatures_Type1(featureType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature>>> = "GetFeatures";
            inst fn GetFeatures_Type_List_1_3(featureType: __il::Gc<crate::System::Type>, featuresOut: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature>>>) -> i32 = "GetFeatures";
            static fn GetInstance(useActiveBuildTarget: bool) -> __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRSettings>;
            static fn Internal_GetAllowRecentering() -> bool;
            static fn Internal_GetColorSubmissionModes(colorSubmissionMode: __il::Gc<__il::Il2CppArray<i32>>, arraySize: i32) -> i32;
            static fn Internal_GetDepthSubmissionMode() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_DepthSubmissionMode;
            static fn Internal_GetFloorOffset() -> f32;
            static fn Internal_GetIsUsingLegacyXRDisplay() -> bool;
            static fn Internal_GetLatencyOptimization() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_LatencyOptimization;
            static fn Internal_GetRenderMode() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_RenderMode;
            static fn Internal_GetSpaceWarpMotionVectorTextureFormat() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_SpaceWarpMotionVectorTextureFormat;
            static fn Internal_GetUseOpenXRPredictedTime() -> bool;
            static fn Internal_GetUsedFoveatedRenderingApi() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_BackendFovationApi;
            static fn Internal_RegenerateTrackingOrigin();
            static fn Internal_SetAllowRecentering(active: bool, height: f32);
            static fn Internal_SetColorSubmissionMode(colorSubmissionMode: __il::Gc<__il::Il2CppArray<crate::UnityEngine::XR::OpenXR::OpenXRSettings_ColorSubmissionModeGroup>>);
            static fn Internal_SetColorSubmissionModes(colorSubmissionMode: __il::Gc<__il::Il2CppArray<i32>>, arraySize: i32);
            static fn Internal_SetDepthSubmissionMode(depthSubmissionMode: crate::UnityEngine::XR::OpenXR::OpenXRSettings_DepthSubmissionMode);
            static fn Internal_SetHasEyeTrackingPermissions(value: bool);
            static fn Internal_SetLatencyOptimization(latencyOptimzation: crate::UnityEngine::XR::OpenXR::OpenXRSettings_LatencyOptimization);
            static fn Internal_SetMultiviewRenderRegionsOptimizationMode(mode: crate::UnityEngine::XR::OpenXR::OpenXRSettings_MultiviewRenderRegionsOptimizationMode);
            static fn Internal_SetOptimizeBufferDiscards(enabled: bool);
            static fn Internal_SetRenderMode(renderMode: crate::UnityEngine::XR::OpenXR::OpenXRSettings_RenderMode);
            static fn Internal_SetSpaceWarpMotionVectorTextureFormat(spaceWarpMotionVectorTextureFormat: crate::UnityEngine::XR::OpenXR::OpenXRSettings_SpaceWarpMotionVectorTextureFormat);
            static fn Internal_SetSymmetricProjection(enabled: bool);
            static fn Internal_SetUseOpenXRPredictedTime(enabled: bool);
            static fn Internal_SetUsedFoveatedRenderingApi(api: crate::UnityEngine::XR::OpenXR::OpenXRSettings_BackendFovationApi);
            static fn IsPermissionGranted(permissionName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn LogRendererSettings(diagnosticsSectionHandle: u64);
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            static fn PermissionGrantedCallback(permissionName: __il::Gc<__il::Il2CppString>);
            static fn RefreshRecenterSpace();
            static fn SetAllowRecentering(allowRecentering: bool, floorOffset: f32);
            inst fn _ctor() = ".ctor";
            static fn get_ActiveBuildTargetInstance() -> __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRSettings>;
            static fn get_AllowRecentering() -> bool;
            static fn get_FloorOffset() -> f32;
            static fn get_Instance() -> __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRSettings>;
            inst fn get_autoColorSubmissionMode() -> bool;
            inst fn get_colorSubmissionModes() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::XR::OpenXR::OpenXRSettings_ColorSubmissionModeGroup>>;
            inst fn get_depthSubmissionMode() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_DepthSubmissionMode;
            inst fn get_featureCount() -> i32;
            inst fn get_foveatedRenderingApi() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_BackendFovationApi;
            inst fn get_latencyOptimization() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_LatencyOptimization;
            inst fn get_multiviewRenderRegionsOptimizationMode() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_MultiviewRenderRegionsOptimizationMode;
            inst fn get_optimizeBufferDiscards() -> bool;
            inst fn get_optimizeMultiviewRenderRegions() -> bool;
            inst fn get_renderMode() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_RenderMode;
            inst fn get_spacewarpMotionVectorTextureFormat() -> crate::UnityEngine::XR::OpenXR::OpenXRSettings_SpaceWarpMotionVectorTextureFormat;
            inst fn get_symmetricProjection() -> bool;
            inst fn get_useOpenXRPredictedTime() -> bool;
            inst fn set_autoColorSubmissionMode(value: bool);
            inst fn set_colorSubmissionModes(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::XR::OpenXR::OpenXRSettings_ColorSubmissionModeGroup>>);
            inst fn set_depthSubmissionMode(value: crate::UnityEngine::XR::OpenXR::OpenXRSettings_DepthSubmissionMode);
            inst fn set_foveatedRenderingApi(value: crate::UnityEngine::XR::OpenXR::OpenXRSettings_BackendFovationApi);
            inst fn set_latencyOptimization(value: crate::UnityEngine::XR::OpenXR::OpenXRSettings_LatencyOptimization);
            inst fn set_multiviewRenderRegionsOptimizationMode(value: crate::UnityEngine::XR::OpenXR::OpenXRSettings_MultiviewRenderRegionsOptimizationMode);
            inst fn set_optimizeBufferDiscards(value: bool);
            inst fn set_optimizeMultiviewRenderRegions(value: bool);
            inst fn set_renderMode(value: crate::UnityEngine::XR::OpenXR::OpenXRSettings_RenderMode);
            inst fn set_spacewarpMotionVectorTextureFormat(value: crate::UnityEngine::XR::OpenXR::OpenXRSettings_SpaceWarpMotionVectorTextureFormat);
            inst fn set_symmetricProjection(value: bool);
            inst fn set_useOpenXRPredictedTime(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRSettings+BackendFovationApi")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRSettings/BackendFovationApi")]
    enum OpenXRSettings_BackendFovationApi: u8 {
        Legacy = 0u8,
        QuadViews = 2u8,
        SRPFoveation = 1u8,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRSettings+ColorSubmissionModeGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRSettings/ColorSubmissionModeGroup")]
    enum OpenXRSettings_ColorSubmissionModeGroup: i32 {
        kRenderTextureFormatGroup1010102_Float = 1i32,
        kRenderTextureFormatGroup111110_Float = 4i32,
        kRenderTextureFormatGroup16161616_Float = 2i32,
        kRenderTextureFormatGroup565 = 3i32,
        kRenderTextureFormatGroup8888 = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRSettings+ColorSubmissionModeList")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRSettings/ColorSubmissionModeList", feature = "UnityEngine+XR+OpenXR+OpenXRSettings+ColorSubmissionModeList")]
    class OpenXRSettings_ColorSubmissionModeList: __il::Il2CppObject {
        fields {
            pub m_List: __il::Gc<__il::Il2CppArray<crate::UnityEngine::XR::OpenXR::OpenXRSettings_ColorSubmissionModeGroup>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRSettings+DepthSubmissionMode")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRSettings/DepthSubmissionMode")]
    enum OpenXRSettings_DepthSubmissionMode: i32 {
        Depth16Bit = 1i32,
        Depth24Bit = 2i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRSettings+LatencyOptimization")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRSettings/LatencyOptimization")]
    enum OpenXRSettings_LatencyOptimization: i32 {
        PrioritizeInputPolling = 1i32,
        PrioritizeRendering = 0i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRSettings+MultiviewRenderRegionsOptimizationMode"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRSettings/MultiviewRenderRegionsOptimizationMode")]
    enum OpenXRSettings_MultiviewRenderRegionsOptimizationMode: u8 {
        AllPasses = 2u8,
        FinalPass = 1u8,
        None = 0u8,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRSettings+RenderMode")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRSettings/RenderMode")]
    enum OpenXRSettings_RenderMode: i32 {
        MultiPass = 0i32,
        SinglePassInstanced = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRSettings+SpaceWarpMotionVectorTextureFormat"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRSettings/SpaceWarpMotionVectorTextureFormat")]
    enum OpenXRSettings_SpaceWarpMotionVectorTextureFormat: i32 {
        RG16f = 1i32,
        RGBA16f = 0i32,
    }
}
