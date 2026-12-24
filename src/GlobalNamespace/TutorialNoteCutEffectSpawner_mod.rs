use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialNoteCutEffectSpawner")]
cordl_type! {
    #[il2cpp("", "TutorialNoteCutEffectSpawner", feature = "TutorialNoteCutEffectSpawner")]
    class TutorialNoteCutEffectSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _failFlyingTextSpawner: __il::Gc<crate::GlobalNamespace::FlyingTextSpawner>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
        }
        consts {
            kCutHarderFlyingTextLocalizationKey: &'static str = "CUT_HARDER_FLYING_TEXT";
            kDoNotCutFlyingTextLocalizationKey: &'static str = "DO_NOT_CUT_FLYING_TEXT";
            kTooSoonFlyingTextLocalizationKey: &'static str = "TOO_SOON_FLYING_TEXT";
            kWrongColorFlyingTextLocalizationKey: &'static str = "WRONG_COLOR_FLYING_TEXT";
            kWrongDirectionFlyingTextLocalizationKey: &'static str = "WRONG_DIRECTION_FLYING_TEXT";
        }
        methods {
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
