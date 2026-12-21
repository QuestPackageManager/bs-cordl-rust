use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ImageViewBase")]
cordl_type! {
    #[il2cpp("HMUI", "ImageViewBase", feature = "HMUI+ImageViewBase")]
    class ImageViewBase: crate::UnityEngine::UI::Image {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(91) fn get_color0() -> crate::UnityEngine::Color;
            virtual(93) fn get_color1() -> crate::UnityEngine::Color;
            virtual(89) fn get_gradient() -> bool;
            virtual(92) fn set_color0(value: crate::UnityEngine::Color);
            virtual(94) fn set_color1(value: crate::UnityEngine::Color);
            virtual(90) fn set_gradient(value: bool);
        }
    }
}
