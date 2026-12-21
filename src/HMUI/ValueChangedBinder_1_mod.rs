use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ValueChangedBinder_1")]
cordl_type! {
    #[il2cpp("HMUI", "ValueChangedBinder`1", feature = "HMUI+ValueChangedBinder_1")]
    class ValueChangedBinder_1<T>: __il::Il2CppObject {
        fields {
            pub _bindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::HMUI::IValueChanger_1<T>>, __il::Gc<crate::System::Action_1<T>>>>>>,
        }
        methods {
            inst fn AddBinding(valueChanger: __il::Gc<crate::HMUI::IValueChanger_1<T>>, action: __il::Gc<crate::System::Action_1<T>>);
            inst fn AddBindings(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::HMUI::IValueChanger_1<T>>, __il::Gc<crate::System::Action_1<T>>>>>>);
            inst fn ClearBindings();
            inst fn Init();
            ctor fn New_0();
            ctor fn New_IValueChanger_1_Action_1_1(valueChanger: __il::Gc<crate::HMUI::IValueChanger_1<T>>, action: __il::Gc<crate::System::Action_1<T>>);
            ctor fn New_List_1_2(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::HMUI::IValueChanger_1<T>>, __il::Gc<crate::System::Action_1<T>>>>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IValueChanger_1_Action_1_1(valueChanger: __il::Gc<crate::HMUI::IValueChanger_1<T>>, action: __il::Gc<crate::System::Action_1<T>>) = ".ctor";
            inst fn _ctor_List_1_2(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::HMUI::IValueChanger_1<T>>, __il::Gc<crate::System::Action_1<T>>>>>>) = ".ctor";
        }
    }
}
