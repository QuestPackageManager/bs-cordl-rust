use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+IconSegmentedControlCell")]
cordl_type! {
    #[il2cpp("HMUI", "IconSegmentedControlCell", feature = "HMUI+IconSegmentedControlCell")]
    class IconSegmentedControlCell: crate::HMUI::SegmentedControlCell, marker = UnityObject {
        fields {
            pub _icon: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _hoverHint: __il::Gc<crate::HMUI::HoverHint>,
            pub _backgroundGameObject: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_sprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn set_hideBackgroundImage(value: bool);
            inst fn set_hintText(value: __il::Gc<__il::Il2CppString>);
            inst fn set_iconSize(value: f32);
            inst fn set_sprite(value: __il::Gc<crate::UnityEngine::Sprite>);
        }
    }
}
