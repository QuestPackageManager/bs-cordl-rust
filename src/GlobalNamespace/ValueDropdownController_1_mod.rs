use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ValueDropdownController_1")]
cordl_type! {
    #[il2cpp("", "ValueDropdownController`1", feature = "ValueDropdownController_1")]
    class ValueDropdownController_1<T>: crate::UnityEngine::MonoBehaviour, contract = ValueDropdownController_1_Methods, marker = UnityObject {
        fields {
            pub _simpleTextDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub didSelectCellWithIdxEvent: __il::Gc<crate::System::Action_2<i32, T>>,
            pub _namedValues: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<T, __il::Gc<__il::Il2CppString>>>>>,
        }
        methods {
            inst fn GetIdxForValue(value: T) -> i32;
            abstract(4) fn GetNamedValues() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<T, __il::Gc<__il::Il2CppString>>>>>;
            inst fn GetSelectedItemValue() -> T;
            inst fn HandleSimpleTextDropdownDidSelectCellWithIdx(dropdownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SelectCellWithValue(value: T);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_2<i32, T>>);
            inst fn get_innerDropdown() -> __il::Gc<crate::HMUI::SimpleTextDropdown>;
            inst fn get_namedValues() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<T, __il::Gc<__il::Il2CppString>>>>>;
            inst fn remove_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_2<i32, T>>);
        }
    }
}
