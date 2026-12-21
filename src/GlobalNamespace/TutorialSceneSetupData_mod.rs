use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialSceneSetupData")]
cordl_type! {
    #[il2cpp("", "TutorialSceneSetupData", feature = "TutorialSceneSetupData")]
    class TutorialSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
        }
        methods {
            ctor fn New(playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>);
            inst fn _ctor(playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>) = ".ctor";
        }
    }
}
