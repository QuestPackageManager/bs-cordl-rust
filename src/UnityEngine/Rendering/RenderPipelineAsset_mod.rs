use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipelineAsset", feature = "UnityEngine+Rendering+RenderPipelineAsset")]
    class RenderPipelineAsset: crate::UnityEngine::ScriptableObject, contract = RenderPipelineAsset_Methods, marker = UnityObject {
        fields {
            pub _requiresCompatibleRenderPipelineGlobalSettings_k__BackingField: bool,
        }
        methods {
            abstract(24) fn CreatePipeline() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipeline>;
            virtual(26) fn EnsureGlobalSettings();
            inst fn InternalCreatePipeline() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipeline>;
            ctor fn New();
            virtual(28) fn OnDisable();
            virtual(27) fn OnValidate();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_autodeskInteractiveMaskedShader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(5) fn get_autodeskInteractiveShader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(6) fn get_autodeskInteractiveTransparentShader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(18) fn get_default2DMaskMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(17) fn get_default2DMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(12) fn get_defaultLineMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(4) fn get_defaultMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(11) fn get_defaultParticleMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(19) fn get_defaultShader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(20) fn get_defaultSpeedTree7Shader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(21) fn get_defaultSpeedTree8Shader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(22) fn get_defaultSpeedTree9Shader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(13) fn get_defaultTerrainMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(16) fn get_defaultUIETC1SupportedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(14) fn get_defaultUIMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(15) fn get_defaultUIOverdrawMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(25) fn get_pipelineType() -> __il::Gc<crate::System::Type>;
            inst fn get_pipelineTypeFullName() -> __il::Gc<__il::Il2CppString>;
            virtual(32) fn get_prefixedRenderingLayerMaskNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(23) fn get_renderPipelineShaderTag() -> __il::Gc<__il::Il2CppString>;
            virtual(30) fn get_renderPipelineType() -> __il::Gc<crate::System::Type>;
            virtual(31) fn get_renderingLayerMaskNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(29) fn get_requiresCompatibleRenderPipelineGlobalSettings() -> bool;
            virtual(10) fn get_terrainDetailGrassBillboardShader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(9) fn get_terrainDetailGrassShader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(8) fn get_terrainDetailLitShader() -> __il::Gc<crate::UnityEngine::Shader>;
        }
    }
}
