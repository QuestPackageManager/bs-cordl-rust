use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+TextSpan")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "TextSpan", feature = "UnityEngine+TextCore+TextSpan")]
    struct TextSpan {
        fields {
            pub startIndex: i32,
            pub length: i32,
            pub fontAsset: crate::System::IntPtr,
            pub fontSize: i32,
            pub color: crate::UnityEngine::Color32,
            pub fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
            pub fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
            pub linkID: i32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
