use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IObservableChange")]
cordl_type! {
    #[il2cpp("", "IObservableChange", feature = "IObservableChange")]
    interface IObservableChange, contract = IObservableChange_Methods {
        methods {
            virtual(0) fn add_didChangeEvent(value: __il::Gc<crate::System::Action>);
            virtual(1) fn remove_didChangeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
