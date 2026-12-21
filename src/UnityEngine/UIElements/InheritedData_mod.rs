use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+InheritedData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "InheritedData", feature = "UnityEngine+UIElements+InheritedData")]
    struct InheritedData {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::InheritedData>,
            crate::UnityEngine::UIElements::IStyleDataGroup_1<crate::UnityEngine::UIElements::InheritedData>,
        }
        fields {
            pub color: crate::UnityEngine::Color,
            pub fontSize: crate::UnityEngine::UIElements::Length,
            pub letterSpacing: crate::UnityEngine::UIElements::Length,
            pub textShadow: crate::UnityEngine::UIElements::TextShadow,
            pub unityEditorTextRenderingMode: crate::UnityEngine::UIElements::EditorTextRenderingMode,
            pub unityFont: __il::Gc<crate::UnityEngine::Font>,
            pub unityFontDefinition: crate::UnityEngine::UIElements::FontDefinition,
            pub unityFontStyleAndWeight: crate::UnityEngine::FontStyle,
            pub unityMaterial: crate::UnityEngine::UIElements::MaterialDefinition,
            pub unityParagraphSpacing: crate::UnityEngine::UIElements::Length,
            pub unityTextAlign: crate::UnityEngine::TextAnchor,
            pub unityTextAutoSize: crate::UnityEngine::UIElements::TextAutoSize,
            pub unityTextGenerator: crate::UnityEngine::TextGeneratorType,
            pub unityTextOutlineColor: crate::UnityEngine::Color,
            pub unityTextOutlineWidth: f32,
            pub visibility: crate::UnityEngine::UIElements::Visibility,
            pub whiteSpace: crate::UnityEngine::UIElements::WhiteSpace,
            pub wordSpacing: crate::UnityEngine::UIElements::Length,
        }
        methods {
            inst fn Copy() -> crate::UnityEngine::UIElements::InheritedData;
            inst fn CopyFrom(other: __il::ByRefMut<crate::UnityEngine::UIElements::InheritedData>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InheritedData0(other: crate::UnityEngine::UIElements::InheritedData) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::InheritedData, rhs: crate::UnityEngine::UIElements::InheritedData) -> bool;
        }
    }
}
