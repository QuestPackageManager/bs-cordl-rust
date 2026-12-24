use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextureEffectSO")]
cordl_type! {
    #[il2cpp("", "TextureEffectSO", feature = "TextureEffectSO")]
    class TextureEffectSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        methods {
            virtual(5) fn BindAndFetchTempTextureHandles(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IUnsafeRenderGraphBuilder>, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, destDesc: crate::UnityEngine::RenderTextureDescriptor, textureHandles: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>);
            ctor fn New();
            virtual(6) fn Render(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, src: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, dest: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, tempTextures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
