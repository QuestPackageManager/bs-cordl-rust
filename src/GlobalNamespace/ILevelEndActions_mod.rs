use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILevelEndActions")]
cordl_type! {
    #[il2cpp("", "ILevelEndActions", feature = "ILevelEndActions")]
    interface ILevelEndActions, contract = ILevelEndActions_Methods {
        methods {
            virtual(2) fn add_levelFailedEvent(value: __il::Gc<crate::System::Action>);
            virtual(0) fn add_levelFinishedEvent(value: __il::Gc<crate::System::Action>);
            virtual(3) fn remove_levelFailedEvent(value: __il::Gc<crate::System::Action>);
            virtual(1) fn remove_levelFinishedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
