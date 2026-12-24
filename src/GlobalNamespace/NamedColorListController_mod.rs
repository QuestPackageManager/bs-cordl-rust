use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NamedColorListController")]
cordl_type! {
    #[il2cpp("", "NamedColorListController", feature = "NamedColorListController")]
    class NamedColorListController: crate::GlobalNamespace::ListColorController, marker = UnityObject {
        implements {
            crate::HMUI::IValueChanger_1<i32>,
        }
        fields {
            pub _textValuePairs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedColorListController_ColorValuePair>>>,
            pub _value: i32,
            pub valueChangedEvent: __il::Gc<crate::System::Action_1<i32>>,
        }
        types {
            #[cfg(feature = "NamedColorListController+ColorValuePair")]
            pub ColorValuePair = crate::GlobalNamespace::NamedColorListController_ColorValuePair;
        }
        methods {
            virtual(8) fn ApplyValue(idx: i32);
            virtual(9) fn ColorForValue(idx: i32) -> crate::UnityEngine::Color;
            virtual(7) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            inst fn Init(values: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedColorListController_ColorValuePair>>>, value: i32);
            ctor fn New();
            inst fn SetValue(value: i32);
            inst fn _ctor() = ".ctor";
            inst fn add_valueChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn remove_valueChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
#[cfg(feature = "cordl_class_NamedColorListController+ColorValuePair")]
cordl_type! {
    #[il2cpp("", "NamedColorListController/ColorValuePair", feature = "NamedColorListController+ColorValuePair")]
    class NamedColorListController_ColorValuePair: __il::Il2CppObject {
        fields {
            pub color: crate::UnityEngine::Color,
            pub value: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
