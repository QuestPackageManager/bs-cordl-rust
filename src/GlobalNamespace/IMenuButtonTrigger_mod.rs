use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMenuButtonTrigger")]
cordl_type! {
    #[il2cpp("", "IMenuButtonTrigger", feature = "IMenuButtonTrigger")]
    interface IMenuButtonTrigger, contract = IMenuButtonTrigger_Methods {
        methods {
            virtual(0) fn add_menuButtonTriggeredEvent(value: __il::Gc<crate::System::Action>);
            virtual(1) fn remove_menuButtonTriggeredEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
