use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelPackGroup")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelPackGroup", feature = "BeatmapLevelPackGroup")]
    class BeatmapLevelPackGroup: __il::Il2CppObject {
        fields {
            pub _groupName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _beatmapLevelPacks_k__BackingField: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
        }
        methods {
            ctor fn New(groupName: __il::Gc<__il::Il2CppString>, collections: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn UpdateBeatmapLevelPacks(beatmapLevelPacks: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn _ctor(groupName: __il::Gc<__il::Il2CppString>, collections: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>) = ".ctor";
            inst fn get_beatmapLevelPacks() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>;
            inst fn get_groupName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_beatmapLevelPacks(value: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
        }
    }
}
