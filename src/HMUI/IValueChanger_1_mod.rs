use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+IValueChanger_1")]
cordl_type! {
    #[il2cpp("HMUI", "IValueChanger`1", feature = "HMUI+IValueChanger_1")]
    interface IValueChanger_1<T>, contract = IValueChanger_1_Methods {
        methods {
            virtual(0) fn add_valueChangedEvent(value: __il::Gc<crate::System::Action_1<T>>);
            virtual(1) fn remove_valueChangedEvent(value: __il::Gc<crate::System::Action_1<T>>);
        }
    }
}
