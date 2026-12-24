use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ImageViewBase")]
cordl_type! {
    #[il2cpp("HMUI", "ImageViewBase", feature = "HMUI+ImageViewBase")]
    class ImageViewBase: crate::UnityEngine::UI::Image, contract = ImageViewBase_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(91) fn get_color0() -> crate::UnityEngine::Color;
            abstract(93) fn get_color1() -> crate::UnityEngine::Color;
            abstract(89) fn get_gradient() -> bool;
            abstract(92) fn set_color0(value: crate::UnityEngine::Color);
            abstract(94) fn set_color1(value: crate::UnityEngine::Color);
            abstract(90) fn set_gradient(value: bool);
        }
    }
}
