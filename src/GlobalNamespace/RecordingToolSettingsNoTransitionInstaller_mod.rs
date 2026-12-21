use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolSettingsNoTransitionInstaller")]
cordl_type! {
    #[il2cpp("", "RecordingToolSettingsNoTransitionInstaller", feature = "RecordingToolSettingsNoTransitionInstaller")]
    class RecordingToolSettingsNoTransitionInstaller: crate::Zenject::NoTransitionInstaller {
        fields {
            pub _scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::RecordingToolScenesTransitionSetupDataSO>,
            pub _recordingToolManager: __il::Gc<crate::GlobalNamespace::RecordingToolManager>,
        }
        methods {
            virtual(4) fn InstallBindings(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn WaitForTransition(setupData: __il::Gc<crate::GlobalNamespace::RecordingToolSceneSetupData>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
        }
    }
}
