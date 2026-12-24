use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IComboController")]
cordl_type! {
    #[il2cpp("", "IComboController", feature = "IComboController")]
    interface IComboController, contract = IComboController_Methods {
        methods {
            virtual(2) fn add_comboBreakingEventHappenedEvent(value: __il::Gc<crate::System::Action>);
            virtual(0) fn add_comboDidChangeEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            virtual(3) fn remove_comboBreakingEventHappenedEvent(value: __il::Gc<crate::System::Action>);
            virtual(1) fn remove_comboDidChangeEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
