use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DeeplinkManagerToDestinationRequestManagerAdapter")]
cordl_type! {
    #[il2cpp("", "DeeplinkManagerToDestinationRequestManagerAdapter", feature = "DeeplinkManagerToDestinationRequestManagerAdapter")]
    class DeeplinkManagerToDestinationRequestManagerAdapter: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IDestinationRequestManager,
        }
        fields {
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _telemetryModel: __il::Gc<crate::Analytics::Model::TelemetryModel>,
            pub didSendMenuDestinationRequestEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MenuDestination>>>,
            pub _currentMenuDestinationRequest: __il::Gc<crate::GlobalNamespace::MenuDestination>,
        }
        methods {
            inst fn Clear();
            inst fn HandleDeeplinkManagerDidReceiveDeeplink(deeplink: __il::Gc<crate::GlobalNamespace::Deeplink>);
            inst fn Init(deeplinkManager: __il::Gc<crate::GlobalNamespace::IDeeplinkManager>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didSendMenuDestinationRequestEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MenuDestination>>>);
            inst fn get_currentMenuDestinationRequest() -> __il::Gc<crate::GlobalNamespace::MenuDestination>;
            inst fn remove_didSendMenuDestinationRequestEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MenuDestination>>>);
            inst fn set_currentMenuDestinationRequest(value: __il::Gc<crate::GlobalNamespace::MenuDestination>);
        }
    }
}
