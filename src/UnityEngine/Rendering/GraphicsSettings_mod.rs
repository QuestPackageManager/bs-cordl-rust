use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GraphicsSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GraphicsSettings", feature = "UnityEngine+Rendering+GraphicsSettings")]
    class GraphicsSettings: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            static fn GetDefaultMaterial(_cordl_type: crate::UnityEngine::Rendering::DefaultMaterialType) -> __il::Gc<crate::UnityEngine::Material>;
            static fn GetDefaultShader(_cordl_type: crate::UnityEngine::Rendering::DefaultShaderType) -> __il::Gc<crate::UnityEngine::Shader>;
            static fn GetRenderPipelineSettings<T>() -> T;
            static fn GetSettingsForRenderPipeline<T>() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipelineGlobalSettings>;
            static fn HasShaderDefine_BuiltinShaderDefine1(defineHash: crate::UnityEngine::Rendering::BuiltinShaderDefine) -> bool = "HasShaderDefine";
            static fn HasShaderDefine_GraphicsTier_BuiltinShaderDefine0(tier: crate::UnityEngine::Rendering::GraphicsTier, defineHash: crate::UnityEngine::Rendering::BuiltinShaderDefine) -> bool = "HasShaderDefine";
            static fn Internal_GetCurrentRenderPipelineGlobalSettings() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipelineGlobalSettings>;
            static fn Internal_GetSettingsForRenderPipeline(renderpipelineName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Object>;
            static fn Internal_GetSettingsForRenderPipeline_Injected(renderpipelineName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            static fn TryGetCurrentRenderPipelineGlobalSettings(asset: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RenderPipelineGlobalSettings>>) -> bool;
            static fn TryGetRenderPipelineSettings<T>(settings: __il::ByRefMut<T>) -> bool;
            static fn ValidateSetRenderPipelineAsset(newRenderPipelineAsset: __il::Gc<crate::UnityEngine::Rendering::RenderPipelineAsset>);
            static fn get_INTERNAL_currentRenderPipeline() -> __il::Gc<crate::UnityEngine::ScriptableObject>;
            static fn get_INTERNAL_currentRenderPipeline_Injected() -> crate::System::IntPtr;
            static fn get_INTERNAL_defaultRenderPipeline() -> __il::Gc<crate::UnityEngine::ScriptableObject>;
            static fn get_INTERNAL_defaultRenderPipeline_Injected() -> crate::System::IntPtr;
            static fn get_currentRenderPipeline() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipelineAsset>;
            static fn get_currentRenderPipelineAssetType() -> __il::Gc<crate::System::Type>;
            static fn get_defaultRenderPipeline() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipelineAsset>;
            static fn get_isScriptableRenderPipelineEnabled() -> bool;
            static fn get_lightsUseLinearIntensity() -> bool;
            static fn set_INTERNAL_defaultRenderPipeline(value: __il::Gc<crate::UnityEngine::ScriptableObject>);
            static fn set_INTERNAL_defaultRenderPipeline_Injected(value: crate::System::IntPtr);
            static fn set_defaultRenderPipeline(value: __il::Gc<crate::UnityEngine::Rendering::RenderPipelineAsset>);
            static fn set_lightsUseColorTemperature(value: bool);
            static fn set_lightsUseLinearIntensity(value: bool);
            static fn set_useScriptableRenderPipelineBatching(value: bool);
        }
    }
}
