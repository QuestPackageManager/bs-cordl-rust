use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+AbstractGenericMenu")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "AbstractGenericMenu", feature = "UnityEngine+UIElements+AbstractGenericMenu")]
    class AbstractGenericMenu: __il::Il2CppObject, contract = AbstractGenericMenu_Methods {
        methods {
            abstract(6) fn AddDisabledItem(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool);
            abstract(4) fn AddItem_Action0(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool, action: __il::Gc<crate::System::Action>) = "AddItem";
            abstract(5) fn AddItem_Action_1_Il2CppObject1(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool, action: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, data: __il::Gc<__il::Il2CppObject>) = "AddItem";
            abstract(7) fn AddSeparator(path: __il::Gc<__il::Il2CppString>);
            abstract(8) fn DropDown(position: crate::UnityEngine::Rect, targetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dropdownMenuSizeMode: crate::UnityEngine::UIElements::DropdownMenuSizeMode);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
