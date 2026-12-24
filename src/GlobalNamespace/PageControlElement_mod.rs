use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PageControlElement")]
cordl_type! {
    #[il2cpp("", "PageControlElement", feature = "PageControlElement")]
    class PageControlElement: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _imageView: __il::Gc<crate::HMUI::ImageView>,
            pub _selectedColor: crate::UnityEngine::Color,
            pub _unselectedColor: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn SetSelected(isSelected: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
        }
    }
}
