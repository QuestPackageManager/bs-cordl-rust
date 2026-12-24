use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FakeMirrorObjectsInstaller")]
cordl_type! {
    #[il2cpp("", "FakeMirrorObjectsInstaller", feature = "FakeMirrorObjectsInstaller")]
    class FakeMirrorObjectsInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _mirroredGameNoteControllerPrefab: __il::Gc<crate::GlobalNamespace::MirroredGameNoteController>,
            pub _mirroredBurstSliderHeadGameNoteControllerPrefab: __il::Gc<crate::GlobalNamespace::MirroredGameNoteController>,
            pub _mirroredBurstSliderGameNoteControllerPrefab: __il::Gc<crate::GlobalNamespace::MirroredGameNoteController>,
            pub _mirroredBombNoteControllerPrefab: __il::Gc<crate::GlobalNamespace::MirroredBombNoteController>,
            pub _mirroredObstacleControllerPrefab: __il::Gc<crate::GlobalNamespace::MirroredObstacleController>,
            pub _mirroredSliderControllerPrefab: __il::Gc<crate::GlobalNamespace::MirroredSliderController>,
            pub _mirrorRendererGraphicsSettingsPresets: __il::Gc<crate::GlobalNamespace::MirrorRendererGraphicsSettingsPresets>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_mirroredGameNoteControllerPrefab() -> __il::Gc<crate::GlobalNamespace::MirroredGameNoteController>;
        }
    }
}
