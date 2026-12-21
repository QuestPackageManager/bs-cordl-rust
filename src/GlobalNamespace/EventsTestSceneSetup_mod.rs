use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EventsTestSceneSetup")]
cordl_type! {
    #[il2cpp("", "EventsTestSceneSetup", feature = "EventsTestSceneSetup")]
    class EventsTestSceneSetup: crate::Zenject::MonoInstaller {
        fields {
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
