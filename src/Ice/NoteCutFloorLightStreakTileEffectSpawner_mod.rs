use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Ice+NoteCutFloorLightStreakTileEffectSpawner")]
cordl_type! {
    #[il2cpp("Ice", "NoteCutFloorLightStreakTileEffectSpawner", feature = "Ice+NoteCutFloorLightStreakTileEffectSpawner")]
    class NoteCutFloorLightStreakTileEffectSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _floorLightStreakTileEffect: __il::Gc<crate::Ice::FloorLightStreakTileEffect>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _spawnColor: crate::UnityEngine::Color,
        }
        methods {
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_spawnColor() -> crate::UnityEngine::Color;
            inst fn set_spawnColor(value: crate::UnityEngine::Color);
        }
    }
}
