use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusDeeplinkManager")]
cordl_type! {
    #[il2cpp("", "OculusDeeplinkManager", feature = "OculusDeeplinkManager")]
    class OculusDeeplinkManager: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IDeeplinkManager,
        }
        fields {
            pub didReceiveDeeplinkEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::Deeplink>>>,
            pub _currentDeeplink: __il::Gc<crate::GlobalNamespace::Deeplink>,
            pub _oculusPlatformWasInitialized: bool,
        }
        methods {
            inst fn Init();
            inst fn IsAtLeastOneFieldPopulated(deeplink: __il::Gc<crate::GlobalNamespace::Deeplink>) -> bool;
            static fn Log(message: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OculusPlatformWasInitialized();
            inst fn SetJoinIntentReceivedNotificationCallback(message: __il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::GroupPresenceJoinIntent>>>);
            inst fn UpdateDeeplinkMessage(joinIntent: __il::Gc<crate::Oculus::Platform::Models::GroupPresenceJoinIntent>, launchDetails: __il::Gc<crate::Oculus::Platform::Models::LaunchDetails>);
            inst fn _ctor() = ".ctor";
            inst fn add_didReceiveDeeplinkEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::Deeplink>>>);
            inst fn get_currentDeeplink() -> __il::Gc<crate::GlobalNamespace::Deeplink>;
            inst fn remove_didReceiveDeeplinkEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::Deeplink>>>);
        }
    }
}
