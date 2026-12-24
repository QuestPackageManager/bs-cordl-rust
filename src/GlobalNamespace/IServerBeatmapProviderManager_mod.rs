use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IServerBeatmapProviderManager")]
cordl_type! {
    #[il2cpp("", "IServerBeatmapProviderManager", feature = "IServerBeatmapProviderManager")]
    interface IServerBeatmapProviderManager, contract = IServerBeatmapProviderManager_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn GetServerBeatmapProvider() -> __il::Gc<crate::GlobalNamespace::IServerBeatmapProvider>;
            virtual(1) fn RefreshAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
