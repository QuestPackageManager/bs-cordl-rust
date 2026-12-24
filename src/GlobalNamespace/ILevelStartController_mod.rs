use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILevelStartController")]
cordl_type! {
    #[il2cpp("", "ILevelStartController", feature = "ILevelStartController")]
    interface ILevelStartController, contract = ILevelStartController_Methods {
        methods {
            virtual(0) fn add_levelDidStartEvent(value: __il::Gc<crate::System::Action>);
            virtual(1) fn remove_levelDidStartEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
