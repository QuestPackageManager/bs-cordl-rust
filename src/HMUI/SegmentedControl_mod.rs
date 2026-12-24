use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+SegmentedControl")]
cordl_type! {
    #[il2cpp("HMUI", "SegmentedControl", feature = "HMUI+SegmentedControl")]
    class SegmentedControl: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _separatorPrefab: __il::Gc<crate::UnityEngine::Transform>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub didSelectCellEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SegmentedControl>, i32>>,
            pub didPressNonInteractableCellEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SegmentedControl>, i32>>,
            pub _numberOfCells: i32,
            pub _cells: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::SegmentedControlCell>>>,
            pub _separators: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _dataSource: __il::Gc<crate::HMUI::SegmentedControl_IDataSource>,
            pub _selectedCellNumber: i32,
            pub _callbacks: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Action_1<i32>>>>,
            pub _reusableCellPools: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Object>, __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::HMUI::SegmentedControlCell>>>>>,
            pub _cellToPrefabMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::HMUI::SegmentedControlCell>, __il::Gc<crate::UnityEngine::Object>>>,
        }
        types {
            #[cfg(feature = "HMUI+SegmentedControl+IDataSource")]
            IDataSource = crate::HMUI::SegmentedControl_IDataSource;
        }
        methods {
            inst fn CreateCells();
            inst fn GetReusableCell<T>(prefab: __il::Gc<crate::UnityEngine::Object>) -> T;
            inst fn HandleCellSelectionDidChange(selectableCell: __il::Gc<crate::HMUI::SelectableCell>, transitionType: crate::HMUI::SelectableCell_TransitionType, changeOwner: __il::Gc<__il::Il2CppObject>);
            inst fn HandleNonInteractableCellWasPressed(selectableCell: __il::Gc<crate::HMUI::SelectableCell>);
            ctor fn New();
            inst fn ReloadData();
            inst fn SelectCellWithNumber(selectCellNumber: i32);
            inst fn SetCallbackForCell(cellNumber: i32, callback: __il::Gc<crate::System::Action_1<i32>>);
            inst fn _ctor() = ".ctor";
            inst fn add_didPressNonInteractableCellEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SegmentedControl>, i32>>);
            inst fn add_didSelectCellEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SegmentedControl>, i32>>);
            inst fn get_cells() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::HMUI::SegmentedControlCell>>>;
            inst fn get_dataSource() -> __il::Gc<crate::HMUI::SegmentedControl_IDataSource>;
            inst fn get_selectedCellNumber() -> i32;
            inst fn remove_didPressNonInteractableCellEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SegmentedControl>, i32>>);
            inst fn remove_didSelectCellEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SegmentedControl>, i32>>);
            inst fn set_dataSource(value: __il::Gc<crate::HMUI::SegmentedControl_IDataSource>);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+SegmentedControl+IDataSource")]
cordl_type! {
    #[il2cpp("HMUI", "SegmentedControl/IDataSource", feature = "HMUI+SegmentedControl+IDataSource")]
    interface SegmentedControl_IDataSource, contract = SegmentedControl_IDataSource_Methods {
        methods {
            virtual(1) fn CellForCellNumber(cellNumber: i32) -> __il::Gc<crate::HMUI::SegmentedControlCell>;
            virtual(0) fn NumberOfCells() -> i32;
        }
    }
}
