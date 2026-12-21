use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectRenderData")]
cordl_type! {
    #[il2cpp("", "MainEffectRenderData", feature = "MainEffectRenderData")]
    class MainEffectRenderData: __il::Il2CppObject {
        fields {
            pub tempTextureHandles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
