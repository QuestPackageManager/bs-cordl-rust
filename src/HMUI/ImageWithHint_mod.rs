use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ImageWithHint")]
cordl_type! {
    #[il2cpp("HMUI", "ImageWithHint", feature = "HMUI+ImageWithHint")]
    class ImageWithHint: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _image: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _hoverHint: __il::Gc<crate::HMUI::HoverHint>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_imageColor() -> crate::UnityEngine::Color;
            inst fn get_imageViewBase() -> __il::Gc<crate::HMUI::ImageViewBase>;
            inst fn get_sprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn set_hintText(value: __il::Gc<__il::Il2CppString>);
            inst fn set_imageColor(value: crate::UnityEngine::Color);
            inst fn set_sprite(value: __il::Gc<crate::UnityEngine::Sprite>);
        }
    }
}
