use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+NativeTextGenerationSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "NativeTextGenerationSettings", feature = "UnityEngine+TextCore+NativeTextGenerationSettings")]
    struct NativeTextGenerationSettings {
        fields {
            pub fontAsset: crate::System::IntPtr,
            pub textSettings: crate::System::IntPtr,
            pub text: __il::Gc<__il::Il2CppString>,
            pub screenWidth: i32,
            pub screenHeight: i32,
            pub wordWrapEnabled: bool,
            pub overflow: crate::UnityEngine::TextCore::TextOverflow,
            pub languageDirection: crate::UnityEngine::TextCore::LanguageDirection,
            pub vertexPadding: i32,
            pub horizontalAlignment: crate::UnityEngine::TextCore::HorizontalAlignment,
            pub verticalAlignment: crate::UnityEngine::TextCore::VerticalAlignment,
            pub fontSize: i32,
            pub bestFit: bool,
            pub maxFontSize: i32,
            pub minFontSize: i32,
            pub fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
            pub fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
            pub textSpans: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::TextSpan>>,
            pub color: crate::UnityEngine::Color32,
            pub characterSpacing: i32,
            pub wordSpacing: i32,
            pub paragraphSpacing: i32,
            pub preProcessFlags: crate::UnityEngine::TextCore::PreProcessFlags,
        }
        methods {
            inst fn CreateTextSpan() -> crate::UnityEngine::TextCore::TextSpan;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_Default() -> crate::UnityEngine::TextCore::NativeTextGenerationSettings;
            inst fn get_hasLink() -> bool;
        }
    }
}
