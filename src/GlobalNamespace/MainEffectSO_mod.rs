use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectSO")]
cordl_type! {
    #[il2cpp("", "MainEffectSO", feature = "MainEffectSO")]
    class MainEffectSO: crate::GlobalNamespace::PersistentScriptableObject, contract = MainEffectSO_Methods, marker = UnityObject {
        methods {
            virtual(5) fn BindAndFetchTempTextureHandles(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IUnsafeRenderGraphBuilder>, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, destDesc: crate::UnityEngine::RenderTextureDescriptor, textureHandles: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>);
            ctor fn New();
            virtual(8) fn PostRender(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, fade: f32);
            virtual(6) fn PreRender(cmd: __il::Gc<crate::UnityEngine::Rendering::IBaseCommandBuffer>);
            virtual(7) fn Render(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, src: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, bloomTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, dest: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, tempTextures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>, fade: f32);
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_hasPostProcessEffect() -> bool;
        }
    }
}
