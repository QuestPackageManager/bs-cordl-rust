use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ImageWithHintItemsList")]
cordl_type! {
    #[il2cpp("", "ImageWithHintItemsList", feature = "ImageWithHintItemsList")]
    class ImageWithHintItemsList: crate::HMUI::UIItemsList_1<__il::Gc<crate::HMUI::ImageWithHint>>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
