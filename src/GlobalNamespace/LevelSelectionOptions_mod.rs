use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelSelectionOptions")]
cordl_type! {
    #[il2cpp("", "LevelSelectionOptions", feature = "LevelSelectionOptions")]
    struct LevelSelectionOptions {
        fields {
            pub preferredCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub preferredDifficulty: crate::System::Nullable_1<crate::GlobalNamespace::BeatmapDifficulty>,
            pub sortAlphabetically: bool,
            pub isFiltered: bool,
        }
    }
}
