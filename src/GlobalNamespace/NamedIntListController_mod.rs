use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NamedIntListController")]
cordl_type! {
    #[il2cpp("", "NamedIntListController", feature = "NamedIntListController")]
    class NamedIntListController: crate::GlobalNamespace::ListSettingsController, marker = UnityObject {
        implements {
            crate::HMUI::IValueChanger_1<i32>,
        }
        fields {
            pub _textValuePairs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedIntListController_TextValuePair>>>,
            pub _value: i32,
            pub valueChangedEvent: __il::Gc<crate::System::Action_1<i32>>,
        }
        types {
            #[cfg(feature = "NamedIntListController+TextValuePair")]
            pub TextValuePair = crate::GlobalNamespace::NamedIntListController_TextValuePair;
        }
        methods {
            virtual(8) fn ApplyValue(idx: i32);
            virtual(7) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            inst fn InitValues(values: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedIntListController_TextValuePair>>>);
            ctor fn New();
            inst fn SetValue(value: i32);
            virtual(9) fn TextForValue(idx: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn add_valueChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn remove_valueChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
#[cfg(feature = "cordl_class_NamedIntListController+TextValuePair")]
cordl_type! {
    #[il2cpp("", "NamedIntListController/TextValuePair", feature = "NamedIntListController+TextValuePair")]
    class NamedIntListController_TextValuePair: __il::Il2CppObject {
        fields {
            pub localizationKey: __il::Gc<__il::Il2CppString>,
            pub value: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_localizedText() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
