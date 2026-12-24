use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolInstallerSO")]
cordl_type! {
    #[il2cpp("", "RecordingToolInstallerSO", feature = "RecordingToolInstallerSO")]
    class RecordingToolInstallerSO: crate::Zenject::ScriptableObjectInstaller, marker = UnityObject {
        methods {
            virtual(6) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
