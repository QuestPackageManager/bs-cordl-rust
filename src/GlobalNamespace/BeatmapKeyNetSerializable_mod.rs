use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapKeyNetSerializable")]
cordl_type! {
    #[il2cpp("", "BeatmapKeyNetSerializable", feature = "BeatmapKeyNetSerializable")]
    class BeatmapKeyNetSerializable: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<__il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>,
        }
        fields {
            pub _levelID_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _beatmapCharacteristicSerializedName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _difficulty_k__BackingField: crate::GlobalNamespace::BeatmapDifficulty,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Equals_BeatmapKeyNetSerializable0(other: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppString_BeatmapDifficulty1(levelID: __il::Gc<__il::Il2CppString>, beatmapCharacteristicSerializedName: __il::Gc<__il::Il2CppString>, difficulty: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_BeatmapDifficulty1(levelID: __il::Gc<__il::Il2CppString>, beatmapCharacteristicSerializedName: __il::Gc<__il::Il2CppString>, difficulty: crate::GlobalNamespace::BeatmapDifficulty) = ".ctor";
            inst fn get_beatmapCharacteristicSerializedName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_difficulty() -> crate::GlobalNamespace::BeatmapDifficulty;
            inst fn get_levelID() -> __il::Gc<__il::Il2CppString>;
            inst fn set_beatmapCharacteristicSerializedName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_difficulty(value: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn set_levelID(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
