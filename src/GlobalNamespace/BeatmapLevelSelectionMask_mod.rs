use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelSelectionMask")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelSelectionMask", feature = "BeatmapLevelSelectionMask")]
    struct BeatmapLevelSelectionMask {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::BeatmapLevelSelectionMask>,
        }
        fields {
            pub difficulties: crate::GlobalNamespace::BeatmapDifficultyMask,
            pub modifiers: crate::GlobalNamespace::GameplayModifierMask,
            pub songPacks: crate::GlobalNamespace::SongPackMask,
        }
        methods {
            static fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, version: u32) -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
            inst fn Equals_BeatmapLevelSelectionMask1(other: crate::GlobalNamespace::BeatmapLevelSelectionMask) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, version: u32);
            inst fn _ctor(difficulties: crate::GlobalNamespace::BeatmapDifficultyMask, modifiers: crate::GlobalNamespace::GameplayModifierMask, songPacks: crate::GlobalNamespace::SongPackMask) = ".ctor";
            static fn op_Equality(l: crate::GlobalNamespace::BeatmapLevelSelectionMask, r: crate::GlobalNamespace::BeatmapLevelSelectionMask) -> bool;
            static fn op_Inequality(l: crate::GlobalNamespace::BeatmapLevelSelectionMask, r: crate::GlobalNamespace::BeatmapLevelSelectionMask) -> bool;
        }
    }
}
