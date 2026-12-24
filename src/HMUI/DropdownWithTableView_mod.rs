use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+DropdownWithTableView")]
cordl_type! {
    #[il2cpp("HMUI", "DropdownWithTableView", feature = "HMUI+DropdownWithTableView")]
    class DropdownWithTableView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _tableView: __il::Gc<crate::HMUI::TableView>,
            pub _modalView: __il::Gc<crate::HMUI::ModalViewBase>,
            pub _extraSpace: f32,
            pub _numberOfVisibleCells: i32,
            pub _hideOnSelection: bool,
            pub didSelectCellWithIdxEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::DropdownWithTableView>, i32>>,
            pub _selectedIndex_k__BackingField: i32,
        }
        methods {
            virtual(5) fn Awake();
            inst fn GetNewTableViewRectSize(dataSource: __il::Gc<crate::HMUI::TableView_IDataSource>) -> f32;
            inst fn HandleModalViewBlockerClicked();
            inst fn HandleTableViewDidSelectCellWithIdx(tableView: __il::Gc<crate::HMUI::TableView>, idx: i32);
            inst fn Hide(animated: bool);
            inst fn Init(tableViewDataSource: __il::Gc<crate::HMUI::TableView_IDataSource>);
            ctor fn New();
            inst fn OnButtonClick();
            virtual(6) fn OnDestroy();
            inst fn OnDisable();
            virtual(7) fn RefreshSize(dataSource: __il::Gc<crate::HMUI::TableView_IDataSource>);
            inst fn ReloadData();
            virtual(4) fn SelectCellWithIdx(idx: i32);
            inst fn Show(animated: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::DropdownWithTableView>, i32>>);
            inst fn get_interactable() -> bool;
            inst fn get_selectedIndex() -> i32;
            inst fn get_tableViewDataSource() -> __il::Gc<crate::HMUI::TableView_IDataSource>;
            inst fn remove_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::DropdownWithTableView>, i32>>);
            inst fn set_interactable(value: bool);
            inst fn set_selectedIndex(value: i32);
        }
    }
}
