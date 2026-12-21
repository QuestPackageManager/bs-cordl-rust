use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SupportedRenderingFeatures")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SupportedRenderingFeatures", feature = "UnityEngine+Rendering+SupportedRenderingFeatures")]
    class SupportedRenderingFeatures: __il::Il2CppObject {
        fields {
            pub _reflectionProbeModes_k__BackingField: crate::UnityEngine::Rendering::SupportedRenderingFeatures_ReflectionProbeModes,
            pub _defaultMixedLightingModes_k__BackingField: crate::UnityEngine::Rendering::SupportedRenderingFeatures_LightmapMixedBakeModes,
            pub _mixedLightingModes_k__BackingField: crate::UnityEngine::Rendering::SupportedRenderingFeatures_LightmapMixedBakeModes,
            pub _lightmapBakeTypes_k__BackingField: crate::UnityEngine::LightmapBakeType,
            pub _lightmapsModes_k__BackingField: crate::UnityEngine::LightmapsMode,
            pub _enlightenLightmapper_k__BackingField: bool,
            pub _enlighten_k__BackingField: bool,
            pub _skyOcclusion_k__BackingField: bool,
            pub _lightProbeProxyVolumes_k__BackingField: bool,
            pub _motionVectors_k__BackingField: bool,
            pub _receiveShadows_k__BackingField: bool,
            pub _reflectionProbes_k__BackingField: bool,
            pub _reflectionProbesBlendDistance_k__BackingField: bool,
            pub _rendererPriority_k__BackingField: bool,
            pub _rendersUIOverlay_k__BackingField: bool,
            pub _overridesEnvironmentLighting_k__BackingField: bool,
            pub _overridesFog_k__BackingField: bool,
            pub _overridesRealtimeReflectionProbes_k__BackingField: bool,
            pub _overridesOtherLightingSettings_k__BackingField: bool,
            pub _editableMaterialRenderQueue_k__BackingField: bool,
            pub _overridesLODBias_k__BackingField: bool,
            pub _overridesMaximumLODLevel_k__BackingField: bool,
            pub _overridesEnableLODCrossFade_k__BackingField: bool,
            pub _rendererProbes_k__BackingField: bool,
            pub _particleSystemInstancing_k__BackingField: bool,
            pub _ambientProbeBaking_k__BackingField: bool,
            pub _defaultReflectionProbeBaking_k__BackingField: bool,
            pub _overridesShadowmask_k__BackingField: bool,
            pub _overridesLightProbeSystem_k__BackingField: bool,
            pub _supportsHDR_k__BackingField: bool,
            pub _supportsClouds_k__BackingField: bool,
            pub _overridesLightProbeSystemWarningMessage_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+SupportedRenderingFeatures+LightmapMixedBakeModes")]
            pub LightmapMixedBakeModes = crate::UnityEngine::Rendering::SupportedRenderingFeatures_LightmapMixedBakeModes;
            #[cfg(feature = "UnityEngine+Rendering+SupportedRenderingFeatures+ReflectionProbeModes")]
            pub ReflectionProbeModes = crate::UnityEngine::Rendering::SupportedRenderingFeatures_ReflectionProbeModes;
        }
        methods {
            static fn FallbackLightmapperByRef(lightmapperPtr: crate::System::IntPtr);
            static fn FallbackMixedLightingModeByRef(fallbackModePtr: crate::System::IntPtr);
            static fn IsAmbientProbeBakingSupported(isSupportedPtr: crate::System::IntPtr);
            static fn IsDefaultReflectionProbeBakingSupported(isSupportedPtr: crate::System::IntPtr);
            static fn IsLightmapBakeTypeSupported(bakeType: crate::UnityEngine::LightmapBakeType) -> bool;
            static fn IsLightmapBakeTypeSupportedByRef(bakeType: crate::UnityEngine::LightmapBakeType, isSupportedPtr: crate::System::IntPtr);
            static fn IsLightmapperSupportedByRef(lightmapper: i32, isSupportedPtr: crate::System::IntPtr);
            static fn IsLightmapsModeSupportedByRef(mode: crate::UnityEngine::LightmapsMode, isSupportedPtr: crate::System::IntPtr);
            static fn IsMixedLightingModeSupported(mixedMode: crate::UnityEngine::MixedLightingMode) -> bool;
            static fn IsMixedLightingModeSupportedByRef(mixedMode: crate::UnityEngine::MixedLightingMode, isSupportedPtr: crate::System::IntPtr);
            static fn IsRotatingReflectionProbesSupported(isSupportedPtr: crate::System::IntPtr);
            static fn IsUIOverlayRenderedBySRP(isSupportedPtr: crate::System::IntPtr);
            ctor fn New();
            static fn OverridesLightProbeSystem(overridesPtr: crate::System::IntPtr);
            inst fn _ctor() = ".ctor";
            static fn get_active() -> __il::Gc<crate::UnityEngine::Rendering::SupportedRenderingFeatures>;
            inst fn get_ambientProbeBaking() -> bool;
            inst fn get_defaultMixedLightingModes() -> crate::UnityEngine::Rendering::SupportedRenderingFeatures_LightmapMixedBakeModes;
            inst fn get_defaultReflectionProbeBaking() -> bool;
            inst fn get_enlighten() -> bool;
            inst fn get_lightmapBakeTypes() -> crate::UnityEngine::LightmapBakeType;
            inst fn get_lightmapsModes() -> crate::UnityEngine::LightmapsMode;
            inst fn get_mixedLightingModes() -> crate::UnityEngine::Rendering::SupportedRenderingFeatures_LightmapMixedBakeModes;
            inst fn get_overridesLightProbeSystem() -> bool;
            inst fn get_reflectionProbeModes() -> crate::UnityEngine::Rendering::SupportedRenderingFeatures_ReflectionProbeModes;
            inst fn get_rendersUIOverlay() -> bool;
            static fn set_active(value: __il::Gc<crate::UnityEngine::Rendering::SupportedRenderingFeatures>);
            inst fn set_overridesLightProbeSystem(value: bool);
            inst fn set_reflectionProbeModes(value: crate::UnityEngine::Rendering::SupportedRenderingFeatures_ReflectionProbeModes);
            inst fn set_rendersUIOverlay(value: bool);
            inst fn set_skyOcclusion(value: bool);
            inst fn set_supportsHDR(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+SupportedRenderingFeatures+LightmapMixedBakeModes"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SupportedRenderingFeatures/LightmapMixedBakeModes")]
    enum SupportedRenderingFeatures_LightmapMixedBakeModes: i32 {
        IndirectOnly = 1i32,
        None = 0i32,
        Shadowmask = 4i32,
        Subtractive = 2i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+SupportedRenderingFeatures+ReflectionProbeModes"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SupportedRenderingFeatures/ReflectionProbeModes")]
    enum SupportedRenderingFeatures_ReflectionProbeModes: i32 {
        None = 0i32,
        Rotation = 1i32,
    }
}
