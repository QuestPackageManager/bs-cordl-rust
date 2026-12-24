use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+TextSegmentedControlCell")]
cordl_type! {
    #[il2cpp("HMUI", "TextSegmentedControlCell", feature = "HMUI+TextSegmentedControlCell")]
    class TextSegmentedControlCell: crate::HMUI::SegmentedControlCell, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _backgroundGameObject: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_fontSize() -> f32;
            inst fn get_preferredWidth() -> f32;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textOverflowMode() -> crate::TMPro::TextOverflowModes;
            inst fn get_textWrappingMode() -> crate::TMPro::TextWrappingModes;
            inst fn set_fontSize(value: f32);
            inst fn set_hideBackgroundImage(value: bool);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_textOverflowMode(value: crate::TMPro::TextOverflowModes);
            inst fn set_textWrappingMode(value: crate::TMPro::TextWrappingModes);
        }
    }
}
