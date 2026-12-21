use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapInfo")]
cordl_type! {
    #[il2cpp("", "BeatmapInfo", feature = "BeatmapInfo")]
    class BeatmapInfo: __il::Il2CppObject {
        fields {
            pub _characteristic_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _difficulties_k__BackingField: crate::GlobalNamespace::BeatmapDifficultyMask,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_characteristic() -> __il::Gc<__il::Il2CppString>;
            inst fn get_difficulties() -> crate::GlobalNamespace::BeatmapDifficultyMask;
            inst fn set_characteristic(value: __il::Gc<__il::Il2CppString>);
            inst fn set_difficulties(value: crate::GlobalNamespace::BeatmapDifficultyMask);
        }
    }
}
