use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+DropdownWithTitleView")]
cordl_type! {
    #[il2cpp("HMUI", "DropdownWithTitleView", feature = "HMUI+DropdownWithTitleView")]
    class DropdownWithTitleView: crate::HMUI::SimpleTextDropdown, marker = UnityObject {
        fields {
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _titleRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
        }
        methods {
            ctor fn New();
            virtual(7) fn RefreshSize(dataSource: __il::Gc<crate::HMUI::TableView_IDataSource>);
            inst fn _ctor() = ".ctor";
        }
    }
}
