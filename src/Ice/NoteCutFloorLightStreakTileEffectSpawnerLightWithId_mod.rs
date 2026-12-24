use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Ice+NoteCutFloorLightStreakTileEffectSpawnerLightWithId")]
cordl_type! {
    #[il2cpp("Ice", "NoteCutFloorLightStreakTileEffectSpawnerLightWithId", feature = "Ice+NoteCutFloorLightStreakTileEffectSpawnerLightWithId")]
    class NoteCutFloorLightStreakTileEffectSpawnerLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _noteCutFloorLightStreakTileEffectSpawner: __il::Gc<crate::Ice::NoteCutFloorLightStreakTileEffectSpawner>,
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
