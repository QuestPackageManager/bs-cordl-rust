use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VideoProjectionInstaller")]
cordl_type! {
    #[il2cpp("", "VideoProjectionInstaller", feature = "VideoProjectionInstaller")]
    class VideoProjectionInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::EnvironmentSceneSetupData>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
