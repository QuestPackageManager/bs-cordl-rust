use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+MetaRemoteAssets+MetaRemoteAssetsCatalogUpdater")]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets", "MetaRemoteAssetsCatalogUpdater", feature = "BGLib+MetaRemoteAssets+MetaRemoteAssetsCatalogUpdater")]
    class MetaRemoteAssetsCatalogUpdater: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _remoteAssetsManager: __il::Gc<crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager>,
            pub _scenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _checkForCatalogUpdateOngoingTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        consts {
            kGameplaySceneName: &'static str = "GameCore";
            kWaitIntervalInSeconds: i32 = 20i32;
        }
        methods {
            inst fn CheckForCatalogUpdateWithInterval(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Dispose();
            inst fn HandleGameSceneChanged(sceneTransitionType: crate::GlobalNamespace::GameScenesManager_SceneTransitionType, transitionSetupDataSo: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupDataSO>, container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn Initialize();
            ctor fn New(remoteAssetsManager: __il::Gc<crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager>, scenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>);
            inst fn _ctor(remoteAssetsManager: __il::Gc<crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager>, scenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>) = ".ctor";
        }
    }
}
