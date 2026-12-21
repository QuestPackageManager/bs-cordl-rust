use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapIdentifierNetSerializableHelper")]
cordl_type! {
    #[il2cpp("", "BeatmapIdentifierNetSerializableHelper", feature = "BeatmapIdentifierNetSerializableHelper")]
    class BeatmapIdentifierNetSerializableHelper: __il::Il2CppObject {
        methods {
            static fn ToBeatmapKey(beatmapKeySerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>) -> crate::GlobalNamespace::BeatmapKey;
            static fn ToIdentifier(beatmapKey: crate::GlobalNamespace::BeatmapKey) -> __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>;
        }
    }
}
