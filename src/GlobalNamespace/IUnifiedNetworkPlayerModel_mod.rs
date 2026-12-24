use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IUnifiedNetworkPlayerModel")]
cordl_type! {
    #[il2cpp("", "IUnifiedNetworkPlayerModel", feature = "IUnifiedNetworkPlayerModel")]
    interface IUnifiedNetworkPlayerModel, contract = IUnifiedNetworkPlayerModel_Methods {
        implements {
            crate::GlobalNamespace::INetworkPlayerModel,
        }
        methods {
            virtual(4) fn ResetMasterServerReachability();
            virtual(9) fn SetActiveNetworkPlayerModelType(activeNetworkPlayerModelType: crate::GlobalNamespace::UnifiedNetworkPlayerModel_ActiveNetworkPlayerModelType);
            virtual(3) fn SetServerFilter(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration);
            virtual(0) fn add_partyRefreshingEvent(value: __il::Gc<crate::System::Action>);
            virtual(6) fn get_code() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_localServerPort() -> i32;
            virtual(2) fn get_publicServers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            virtual(5) fn get_secret() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn remove_partyRefreshingEvent(value: __il::Gc<crate::System::Action>);
            virtual(8) fn set_localServerPort(value: i32);
        }
    }
}
