use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineGlobalSettings"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineGlobalSettings", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineGlobalSettings")]
    class UniversalRenderPipelineGlobalSettings: crate::UnityEngine::Rendering::RenderPipelineGlobalSettings_2<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineGlobalSettings>, __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline>>, marker = UnityObject {
        fields {
            pub m_ShaderStrippingSetting: __il::Gc<crate::UnityEngine::Rendering::ShaderStrippingSetting>,
            pub m_URPShaderStrippingSetting: __il::Gc<crate::UnityEngine::Rendering::Universal::URPShaderStrippingSetting>,
            pub m_ShaderVariantLogLevel: crate::UnityEngine::Rendering::ShaderVariantLogLevel,
            pub m_ExportShaderVariants: bool,
            pub m_StripDebugVariants: bool,
            pub m_StripUnusedPostProcessingVariants: bool,
            pub m_StripUnusedVariants: bool,
            pub m_StripScreenCoordOverrideVariants: bool,
            pub supportRuntimeDebugDisplay: bool,
            pub m_EnableRenderGraph: bool,
            pub m_Settings: __il::Gc<crate::UnityEngine::Rendering::RenderPipelineGraphicsSettingsContainer>,
            pub m_AssetVersion: i32,
            pub m_ObsoleteDefaultVolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>,
            pub m_RenderingLayerNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_ValidRenderingLayers: u32,
            pub lightLayerName0: __il::Gc<__il::Il2CppString>,
            pub lightLayerName1: __il::Gc<__il::Il2CppString>,
            pub lightLayerName2: __il::Gc<__il::Il2CppString>,
            pub lightLayerName3: __il::Gc<__il::Il2CppString>,
            pub lightLayerName4: __il::Gc<__il::Il2CppString>,
            pub lightLayerName5: __il::Gc<__il::Il2CppString>,
            pub lightLayerName6: __il::Gc<__il::Il2CppString>,
            pub lightLayerName7: __il::Gc<__il::Il2CppString>,
            pub apvScenesData: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeSceneData>,
        }
        consts {
            defaultAssetName: &'static str = "UniversalRenderPipelineGlobalSettings";
            k_LastVersion: i32 = 10i32;
        }
        methods {
            inst fn GetOrCreateAPVSceneData() -> __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeSceneData>;
            static fn GetOrCreateDefaultVolumeProfile(defaultVolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>) -> __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>;
            inst fn IsAtLastVersion() -> bool;
            ctor fn New();
            virtual(9) fn Reset();
            inst fn ResetRenderingLayerNames();
            inst fn _ctor() = ".ctor";
            inst fn get_lightLayerNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_prefixedLightLayerNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(6) fn get_settingsList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings>>>;
            inst fn get_stripUnusedLODCrossFadeVariants() -> bool;
            inst fn set_stripUnusedLODCrossFadeVariants(value: bool);
        }
    }
}
