use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UIToolkitUtilities+GenericDropdownMenu")]
cordl_type! {
    #[il2cpp("BGLib.UIToolkitUtilities", "GenericDropdownMenu", feature = "BGLib+UIToolkitUtilities+GenericDropdownMenu")]
    class GenericDropdownMenu: __il::Il2CppObject {
        fields {
            pub _dropdownMenu: __il::Gc<crate::UnityEngine::UIElements::GenericDropdownMenu>,
        }
        methods {
            inst fn AddDisabledItem(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool);
            inst fn AddItem_Action0(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool, action: __il::Gc<crate::System::Action>) = "AddItem";
            inst fn AddItem_Action_1_Il2CppObject1(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool, action: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, data: __il::Gc<__il::Il2CppObject>) = "AddItem";
            inst fn AddSeparator(path: __il::Gc<__il::Il2CppString>);
            inst fn DropDown(position: crate::UnityEngine::Rect, targetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, anchored: bool);
            ctor fn New();
            inst fn UpdateItem(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
