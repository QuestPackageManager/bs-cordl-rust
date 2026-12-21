use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelColorSchemeSaveData")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelColorSchemeSaveData", feature = "BeatmapLevelColorSchemeSaveData")]
    class BeatmapLevelColorSchemeSaveData: __il::Il2CppObject {
        fields {
            pub useOverride: bool,
            pub colorScheme: __il::Gc<crate::GlobalNamespace::PlayerSaveData_ColorScheme>,
        }
        methods {
            inst fn IsDefault() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
