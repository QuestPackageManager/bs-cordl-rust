use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BakedLightTexturePacking")]
cordl_type! {
    #[il2cpp("", "BakedLightTexturePacking", feature = "BakedLightTexturePacking")]
    class BakedLightTexturePacking: __il::Il2CppObject {
        consts {
            kBakedLightTexturePackingShaderName: &'static str = "Hidden/BakedLightTexturePacking";
        }
        methods {
            static fn PackTextures(textures: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::RenderTexture>>>, descriptor: crate::UnityEngine::RenderTextureDescriptor) -> __il::Gc<crate::UnityEngine::RenderTexture>;
        }
    }
}
