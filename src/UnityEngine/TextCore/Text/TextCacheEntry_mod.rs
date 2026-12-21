use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextCacheEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextCacheEntry", feature = "UnityEngine+TextCore+Text+TextCacheEntry")]
    struct TextCacheEntry {
        fields {
            pub textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>,
            pub textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>,
            pub lastTimeInCache: f32,
        }
        methods {
            inst fn _ctor(handle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>, info: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>, _cordl_time: f32) = ".ctor";
        }
    }
}
