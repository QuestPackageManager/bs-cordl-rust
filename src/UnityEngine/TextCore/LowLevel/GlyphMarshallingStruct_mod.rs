use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+GlyphMarshallingStruct")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "GlyphMarshallingStruct", feature = "UnityEngine+TextCore+LowLevel+GlyphMarshallingStruct")]
    struct GlyphMarshallingStruct {
        fields {
            pub index: u32,
            pub metrics: crate::UnityEngine::TextCore::GlyphMetrics,
            pub glyphRect: crate::UnityEngine::TextCore::GlyphRect,
            pub scale: f32,
            pub atlasIndex: i32,
            pub classDefinitionType: crate::UnityEngine::TextCore::GlyphClassDefinitionType,
        }
    }
}
