use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRendererData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRendererData", feature = "UnityEngine+Rendering+Universal+ScriptableRendererData")]
    class ScriptableRendererData: crate::UnityEngine::ScriptableObject, contract = ScriptableRendererData_Methods, marker = UnityObject {
        fields {
            pub debugShaders: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererData_DebugShaderResources>,
            pub probeVolumeResources: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererData_ProbeVolumeResources>,
            pub _isInvalidated_k__BackingField: bool,
            pub m_RendererFeatures: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature>>>,
            pub m_RendererFeatureMap: __il::Gc<crate::System::Collections::Generic::List_1<i64>>,
            pub m_UseNativeRenderPass: bool,
            pub m_StripShadowsOffVariants: bool,
            pub m_StripAdditionalLightOffVariants: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRendererData+DebugShaderResources")]
            pub DebugShaderResources = crate::UnityEngine::Rendering::Universal::ScriptableRendererData_DebugShaderResources;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRendererData+ProbeVolumeResources")]
            pub ProbeVolumeResources = crate::UnityEngine::Rendering::Universal::ScriptableRendererData_ProbeVolumeResources;
        }
        methods {
            abstract(8) fn Create() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>;
            inst fn InternalCreateRenderer() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>;
            ctor fn New();
            virtual(10) fn OnEnable();
            virtual(9) fn OnValidate();
            inst fn SetDirty();
            inst fn TryGetRendererFeature<T>(rendererFeature: __il::ByRefMut<T>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_isInvalidated() -> bool;
            inst fn get_rendererFeatures() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature>>>;
            virtual(6) fn get_stripAdditionalLightOffVariants() -> bool;
            virtual(4) fn get_stripShadowsOffVariants() -> bool;
            inst fn get_useNativeRenderPass() -> bool;
            inst fn set_isInvalidated(value: bool);
            virtual(7) fn set_stripAdditionalLightOffVariants(value: bool);
            virtual(5) fn set_stripShadowsOffVariants(value: bool);
            inst fn set_useNativeRenderPass(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRendererData+DebugShaderResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRendererData/DebugShaderResources", feature = "UnityEngine+Rendering+Universal+ScriptableRendererData+DebugShaderResources")]
    class ScriptableRendererData_DebugShaderResources: __il::Il2CppObject {
        fields {
            pub debugReplacementPS: __il::Gc<crate::UnityEngine::Shader>,
            pub hdrDebugViewPS: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRendererData+ProbeVolumeResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRendererData/ProbeVolumeResources", feature = "UnityEngine+Rendering+Universal+ScriptableRendererData+ProbeVolumeResources")]
    class ScriptableRendererData_ProbeVolumeResources: __il::Il2CppObject {
        fields {
            pub probeVolumeDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub probeVolumeFragmentationDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub probeVolumeOffsetDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub probeVolumeSamplingDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub probeSamplingDebugMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub probeSamplingDebugTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub probeVolumeBlendStatesCS: __il::Gc<crate::UnityEngine::ComputeShader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
