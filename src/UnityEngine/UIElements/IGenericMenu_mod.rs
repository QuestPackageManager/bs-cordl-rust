use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IGenericMenu")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IGenericMenu", feature = "UnityEngine+UIElements+IGenericMenu")]
    interface IGenericMenu {
        methods {
            virtual(0) fn AddItem_Action0(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool, action: __il::Gc<crate::System::Action>) = "AddItem";
            virtual(1) fn AddItem_Action_1_Il2CppObject1(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool, action: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, data: __il::Gc<__il::Il2CppObject>) = "AddItem";
            virtual(2) fn DropDown(position: crate::UnityEngine::Rect, targetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, anchored: bool);
        }
    }
}
