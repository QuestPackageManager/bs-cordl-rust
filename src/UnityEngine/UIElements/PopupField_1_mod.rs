use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PopupField_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PopupField`1", feature = "UnityEngine+UIElements+PopupField_1")]
    class PopupField_1<T>: crate::UnityEngine::UIElements::BasePopupField_2<T, T>, fields_at = 0x55c {
        fields {
            pub m_Index: i32,
        }
        methods {
            virtual(156) fn AddMenuItems(menu: __il::Gc<crate::UnityEngine::UIElements::IGenericMenu>);
            inst fn ChangeValueFromMenu(menuItem: T);
            virtual(155) fn GetListItemToDisplay(value: T) -> __il::Gc<__il::Il2CppString>;
            virtual(154) fn GetValueToDisplay() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(label: __il::Gc<__il::Il2CppString>);
            virtual(153) fn SetValueWithoutNotify(newValue: T);
            inst fn _ctor(label: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_index() -> i32;
            virtual(143) fn get_value() -> T;
            inst fn set_index(value: i32);
            virtual(144) fn set_value(value: T);
        }
    }
}
