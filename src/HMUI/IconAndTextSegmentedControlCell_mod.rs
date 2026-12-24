use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+IconAndTextSegmentedControlCell")]
cordl_type! {
    #[il2cpp("HMUI", "IconAndTextSegmentedControlCell", feature = "HMUI+IconAndTextSegmentedControlCell")]
    class IconAndTextSegmentedControlCell: crate::HMUI::SegmentedControlCell, marker = UnityObject {
        fields {
            pub _icon: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            inst fn SetTextActive(active: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_sprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_sprite(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
