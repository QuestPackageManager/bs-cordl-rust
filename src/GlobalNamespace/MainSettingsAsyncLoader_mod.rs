use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainSettingsAsyncLoader")]
cordl_type! {
    #[il2cpp("", "MainSettingsAsyncLoader", feature = "MainSettingsAsyncLoader")]
    class MainSettingsAsyncLoader: crate::BGLib::AppFlow::Initialization::AsyncLoader, marker = UnityObject {
        fields {
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::NetworkConfigSO>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _networkConfig_k__BackingField: __il::Gc<crate::GlobalNamespace::INetworkConfig>,
        }
        types {
            #[cfg(feature = "MainSettingsAsyncLoader+MainSettingsInstaller")]
            pub MainSettingsInstaller = crate::GlobalNamespace::MainSettingsAsyncLoader_MainSettingsInstaller;
            #[cfg(feature = "MainSettingsAsyncLoader+__LoadInternalAsync_g__CreateSettingsManagerAsync_8_0_d")]
            pub __LoadInternalAsync_g__CreateSettingsManagerAsync_8_0_d = crate::GlobalNamespace::MainSettingsAsyncLoader___LoadInternalAsync_g__CreateSettingsManagerAsync_8_0_d;
        }
        methods {
            virtual(5) fn LoadInternalAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn RegisterInstallers(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>);
            static fn _LoadInternalAsync_g__CreateSettingsManagerAsync_8_0(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::SettingsManager>>> = "<LoadInternalAsync>g__CreateSettingsManagerAsync|8_0";
            inst fn _ctor() = ".ctor";
            inst fn get_networkConfig() -> __il::Gc<crate::GlobalNamespace::INetworkConfig>;
            virtual(4) fn get_synchronizationStep() -> crate::BGLib::AppFlow::Initialization::AsyncLoader_SynchronizationStep;
            inst fn set_networkConfig(value: __il::Gc<crate::GlobalNamespace::INetworkConfig>);
        }
    }
}
#[cfg(feature = "cordl_class_MainSettingsAsyncLoader+MainSettingsInstaller")]
cordl_type! {
    #[il2cpp("", "MainSettingsAsyncLoader/MainSettingsInstaller", feature = "MainSettingsAsyncLoader+MainSettingsInstaller")]
    class MainSettingsAsyncLoader_MainSettingsInstaller: crate::Zenject::Installer_1<__il::Gc<crate::GlobalNamespace::MainSettingsAsyncLoader_MainSettingsInstaller>> {
        fields {
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>,
        }
        methods {
            virtual(7) fn InstallBindings();
            ctor fn New(settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>);
            inst fn _ctor(settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_MainSettingsAsyncLoader+__LoadInternalAsync_g__CreateSettingsManagerAsync_8_0_d"
)]
cordl_type! {
    #[il2cpp("", "MainSettingsAsyncLoader/<<LoadInternalAsync>g__CreateSettingsManagerAsync|8_0>d", feature = "MainSettingsAsyncLoader+__LoadInternalAsync_g__CreateSettingsManagerAsync_8_0_d")]
    struct MainSettingsAsyncLoader___LoadInternalAsync_g__CreateSettingsManagerAsync_8_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder_1<__il::Gc<crate::GlobalNamespace::SettingsManager>>,
            pub container: __il::Gc<crate::Zenject::DiContainer>,
            pub _result_5__2: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub __7__wrap2: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub __u__1: crate::System::Runtime::CompilerServices::TaskAwaiter_1<crate::BeatSaber::Settings::Settings>,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
