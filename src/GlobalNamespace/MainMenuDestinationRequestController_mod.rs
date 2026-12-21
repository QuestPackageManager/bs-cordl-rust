use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainMenuDestinationRequestController")]
cordl_type! {
    #[il2cpp("", "MainMenuDestinationRequestController", feature = "MainMenuDestinationRequestController")]
    class MainMenuDestinationRequestController: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _destinationRequestManager: __il::Gc<crate::GlobalNamespace::IDestinationRequestManager>,
            pub _menuScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MenuScenesTransitionSetupDataSO>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleDestinationRequestManagerDidSendMenuDestinationRequest(menuDestination: __il::Gc<crate::GlobalNamespace::MenuDestination>);
            inst fn HandleGameScenesManagerInstallEarlyBindings(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupDataSO>, container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn Initialize();
            ctor fn New();
            inst fn ProcessDestinationRequest(menuDestination: __il::Gc<crate::GlobalNamespace::MenuDestination>);
            inst fn _ctor() = ".ctor";
        }
    }
}
