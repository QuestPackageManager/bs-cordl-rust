use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IDestinationRequestManager")]
cordl_type! {
    #[il2cpp("", "IDestinationRequestManager", feature = "IDestinationRequestManager")]
    interface IDestinationRequestManager, contract = IDestinationRequestManager_Methods {
        methods {
            virtual(4) fn Clear();
            virtual(0) fn add_didSendMenuDestinationRequestEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MenuDestination>>>);
            virtual(2) fn get_currentMenuDestinationRequest() -> __il::Gc<crate::GlobalNamespace::MenuDestination>;
            virtual(1) fn remove_didSendMenuDestinationRequestEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MenuDestination>>>);
            virtual(3) fn set_currentMenuDestinationRequest(value: __il::Gc<crate::GlobalNamespace::MenuDestination>);
        }
    }
}
