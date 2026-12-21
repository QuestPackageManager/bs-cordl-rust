use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+TextCoreSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "TextCoreSettings", feature = "UnityEngine+UIElements+UIR+TextCoreSettings")]
    struct TextCoreSettings {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::UIR::TextCoreSettings>,
        }
        fields {
            pub faceColor: crate::UnityEngine::Color,
            pub outlineColor: crate::UnityEngine::Color,
            pub outlineWidth: f32,
            pub underlayColor: crate::UnityEngine::Color,
            pub underlayOffset: crate::UnityEngine::Vector2,
            pub underlaySoftness: f32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TextCoreSettings1(other: crate::UnityEngine::UIElements::UIR::TextCoreSettings) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
