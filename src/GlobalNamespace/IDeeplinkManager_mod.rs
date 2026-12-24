use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IDeeplinkManager")]
cordl_type! {
    #[il2cpp("", "IDeeplinkManager", feature = "IDeeplinkManager")]
    interface IDeeplinkManager, contract = IDeeplinkManager_Methods {
        methods {
            virtual(0) fn add_didReceiveDeeplinkEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::Deeplink>>>);
            virtual(2) fn get_currentDeeplink() -> __il::Gc<crate::GlobalNamespace::Deeplink>;
            virtual(1) fn remove_didReceiveDeeplinkEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::Deeplink>>>);
        }
    }
}
