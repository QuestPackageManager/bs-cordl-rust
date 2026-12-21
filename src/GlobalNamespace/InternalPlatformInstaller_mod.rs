use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InternalPlatformInstaller")]
cordl_type! {
    #[il2cpp("", "InternalPlatformInstaller", feature = "InternalPlatformInstaller")]
    class InternalPlatformInstaller: crate::Zenject::Installer_3<__il::Gc<crate::GlobalNamespace::AppInitSetupData>, __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>, __il::Gc<crate::GlobalNamespace::InternalPlatformInstaller>> {
        fields {
            pub _isTest: bool,
            pub _mockPlatformAdditionalContentModelInitialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>,
        }
        methods {
            inst fn BindAdditionalContentModel();
            inst fn BindAnalyticsModel();
            inst fn BindBeatmapDataAssetFileModel();
            inst fn BindMockPlatformAdditionalContentModel();
            virtual(7) fn InstallBindings();
            ctor fn New(appInitSetupData: __il::Gc<crate::GlobalNamespace::AppInitSetupData>, mockPlatformAdditionalContentModelInitialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>);
            inst fn _ctor(appInitSetupData: __il::Gc<crate::GlobalNamespace::AppInitSetupData>, mockPlatformAdditionalContentModelInitialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>) = ".ctor";
        }
    }
}
