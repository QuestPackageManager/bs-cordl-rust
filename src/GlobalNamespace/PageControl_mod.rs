use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PageControl")]
cordl_type! {
    #[il2cpp("", "PageControl", feature = "PageControl")]
    class PageControl: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _content: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _spacing: f32,
            pub _elementPrefab: __il::Gc<crate::GlobalNamespace::PageControlElement>,
            pub _activeElements: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PageControlElement>>>,
            pub _inactiveElements: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::GlobalNamespace::PageControlElement>>>,
            pub _selectedPage: i32,
            pub _pagesCount: i32,
        }
        methods {
            ctor fn New();
            inst fn SetPagesCount(pagesCount: i32);
            inst fn SetSelectedPageIndex(page: i32);
            inst fn SetVisible(isVisible: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
