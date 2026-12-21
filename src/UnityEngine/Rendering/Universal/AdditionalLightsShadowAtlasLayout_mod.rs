use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+AdditionalLightsShadowAtlasLayout")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "AdditionalLightsShadowAtlasLayout", feature = "UnityEngine+Rendering+Universal+AdditionalLightsShadowAtlasLayout")]
    struct AdditionalLightsShadowAtlasLayout {
        fields {
            pub m_SortedShadowResolutionRequests: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest>,
            pub m_VisibleLightIndexToSortedShadowResolutionRequestsFirstSliceIndex: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_TotalShadowSlicesCount: i32,
            pub m_TotalShadowResolutionRequestCount: i32,
            pub m_TooManyShadowMaps: bool,
            pub m_ShadowSlicesScaleFactor: i32,
            pub m_AtlasSize: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+AdditionalLightsShadowAtlasLayout+ShadowResolutionRequest")]
            pub ShadowResolutionRequest = crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest;
        }
        methods {
            static fn ClearStaticCaches();
            static fn CreateCompareShadowResolutionRequesPredicate() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest, crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest, i32>>;
            static fn EstimateScaleFactorNeededToFitAllShadowsInAtlas(shadowResolutionRequests: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest>>, endIndex: i32, atlasSize: i32) -> i32;
            inst fn GetAtlasSize() -> i32;
            inst fn GetShadowSlicesScaleFactor() -> i32;
            inst fn GetSliceShadowResolutionRequest(originalVisibleLightIndex: i32, sliceIndex: i32) -> crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest;
            inst fn GetSortedShadowResolutionRequest(sortedShadowResolutionRequestIndex: i32) -> crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest;
            inst fn GetTotalShadowResolutionRequestCount() -> i32;
            inst fn GetTotalShadowSlicesCount() -> i32;
            inst fn HasSpaceForLight(originalVisibleLightIndex: i32) -> bool;
            inst fn HasTooManyShadowMaps() -> bool;
            inst fn _ctor(lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+AdditionalLightsShadowAtlasLayout+ShadowResolutionRequest"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "AdditionalLightsShadowAtlasLayout/ShadowResolutionRequest", feature = "UnityEngine+Rendering+Universal+AdditionalLightsShadowAtlasLayout+ShadowResolutionRequest")]
    struct AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest {
        fields {
            pub visibleLightIndex: u16,
            pub perLightShadowSliceIndex: u16,
            pub requestedResolution: u16,
            pub offsetX: u16,
            pub offsetY: u16,
            pub allocatedResolution: u16,
            pub m_ShadowProperties: crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest_SettingsOptions,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+AdditionalLightsShadowAtlasLayout+ShadowResolutionRequest+SettingsOptions")]
            pub SettingsOptions = crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest_SettingsOptions;
        }
        methods {
            inst fn get_pointLightShadow() -> bool;
            inst fn get_softShadow() -> bool;
            inst fn set_pointLightShadow(value: bool);
            inst fn set_softShadow(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+AdditionalLightsShadowAtlasLayout+ShadowResolutionRequest+SettingsOptions"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "AdditionalLightsShadowAtlasLayout/ShadowResolutionRequest/SettingsOptions")]
    enum AdditionalLightsShadowAtlasLayout_ShadowResolutionRequest_SettingsOptions: u16 {
        All = 65535u16,
        None = 0u16,
        PointLightShadow = 2u16,
        SoftShadow = 1u16,
    }
}
