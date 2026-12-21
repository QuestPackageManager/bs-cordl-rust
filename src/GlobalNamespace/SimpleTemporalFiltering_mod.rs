use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleTemporalFiltering")]
cordl_type! {
    #[il2cpp("", "SimpleTemporalFiltering", feature = "SimpleTemporalFiltering")]
    class SimpleTemporalFiltering: __il::Il2CppObject {
        fields {
            pub _temporalFilteringTextures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub _prevTemporalFilteringTextureIdx: i32,
            pub _temporalFilteringMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _bufferTexID: i32,
        }
        methods {
            inst fn CreateRenderTexturesIfNeeded(width: i32, height: i32);
            inst fn FilterTexture(src: __il::Gc<crate::UnityEngine::RenderTexture>) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
