use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+GlyphValueRecord_Legacy")]
cordl_type! {
    #[il2cpp("TMPro", "GlyphValueRecord_Legacy", feature = "TMPro+GlyphValueRecord_Legacy")]
    struct GlyphValueRecord_Legacy {
        fields {
            pub xPlacement: f32,
            pub yPlacement: f32,
            pub xAdvance: f32,
            pub yAdvance: f32,
        }
        methods {
            inst fn _ctor(valueRecord: crate::UnityEngine::TextCore::LowLevel::GlyphValueRecord) = ".ctor";
            static fn op_Addition(a: crate::TMPro::GlyphValueRecord_Legacy, b: crate::TMPro::GlyphValueRecord_Legacy) -> crate::TMPro::GlyphValueRecord_Legacy;
        }
    }
}
