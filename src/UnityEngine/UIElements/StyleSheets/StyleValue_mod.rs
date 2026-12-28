use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StyleValue")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StyleValue", feature = "UnityEngine+UIElements+StyleSheets+StyleValue")]
    struct StyleValue, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<24, u64>,
        }
        accessors {
            safe fn id, set_id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId = 0x0;
            safe fn keyword, set_keyword: crate::UnityEngine::UIElements::StyleKeyword = 0x4;
            safe fn number, set_number: f32 = 0x8;
            unsafe fn length, set_length: crate::UnityEngine::UIElements::Length = 0x8;
            unsafe fn color, set_color: crate::UnityEngine::Color = 0x8;
            unsafe fn resource, set_resource: crate::System::Runtime::InteropServices::GCHandle = 0x8;
            unsafe fn position, set_position: crate::UnityEngine::UIElements::BackgroundPosition = 0x8;
            unsafe fn repeat, set_repeat: crate::UnityEngine::UIElements::BackgroundRepeat = 0x8;
        }
    }
}
