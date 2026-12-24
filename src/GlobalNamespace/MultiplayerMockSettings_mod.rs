use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerMockSettings")]
cordl_type! {
    #[il2cpp("", "MultiplayerMockSettings", feature = "MultiplayerMockSettings")]
    class MultiplayerMockSettings: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _localPlayer: __il::Gc<crate::GlobalNamespace::MockPlayerSettings>,
            pub _otherPlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::MockPlayerSettings>>>,
            pub _quickplayServer: __il::Gc<crate::GlobalNamespace::MockServerSettings>,
            pub _multiplayerStatusData: __il::Gc<crate::GlobalNamespace::MultiplayerStatusData>,
            pub _quickPlaySetupData: __il::Gc<crate::GlobalNamespace::QuickPlaySetupData>,
        }
        methods {
            ctor fn New();
            static fn SharedSettings() -> __il::Gc<crate::GlobalNamespace::MultiplayerMockSettings>;
            inst fn _ctor() = ".ctor";
            inst fn get_localPlayer() -> __il::Gc<crate::GlobalNamespace::MockPlayerSettings>;
            inst fn get_multiplayerStatusData() -> __il::Gc<crate::GlobalNamespace::MultiplayerStatusData>;
            inst fn get_otherPlayers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::MockPlayerSettings>>>;
            inst fn get_quickPlaySetupData() -> __il::Gc<crate::GlobalNamespace::QuickPlaySetupData>;
            inst fn get_quickplayServer() -> __il::Gc<crate::GlobalNamespace::MockServerSettings>;
            inst fn set_multiplayerStatusData(value: __il::Gc<crate::GlobalNamespace::MultiplayerStatusData>);
            inst fn set_quickPlaySetupData(value: __il::Gc<crate::GlobalNamespace::QuickPlaySetupData>);
        }
    }
}
