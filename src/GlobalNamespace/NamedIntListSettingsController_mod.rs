use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NamedIntListSettingsController")]
cordl_type! {
    #[il2cpp("", "NamedIntListSettingsController", feature = "NamedIntListSettingsController")]
    class NamedIntListSettingsController: crate::GlobalNamespace::ListSettingsController, marker = UnityObject {
        fields {
            pub _textValuePairs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedIntListSettingsController_TextValuePair>>>,
            pub valueDidChangeEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub _selectedIndex: i32,
        }
        types {
            #[cfg(feature = "NamedIntListSettingsController+TextValuePair")]
            pub TextValuePair = crate::GlobalNamespace::NamedIntListSettingsController_TextValuePair;
        }
        methods {
            virtual(8) fn ApplyValue(idx: i32);
            virtual(7) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            ctor fn New();
            inst fn SetValue(value: i32, applyValue: bool);
            virtual(9) fn TextForValue(idx: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn add_valueDidChangeEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn remove_valueDidChangeEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
#[cfg(feature = "cordl_class_NamedIntListSettingsController+TextValuePair")]
cordl_type! {
    #[il2cpp("", "NamedIntListSettingsController/TextValuePair", feature = "NamedIntListSettingsController+TextValuePair")]
    class NamedIntListSettingsController_TextValuePair: __il::Il2CppObject {
        fields {
            pub text: __il::Gc<__il::Il2CppString>,
            pub value: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_localizedText() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
