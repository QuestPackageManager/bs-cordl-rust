use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelMask")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelMask", feature = "BeatmapLevelMask")]
    class BeatmapLevelMask: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelMask>>,
        }
        fields {
            pub _bloomFilter: __il::Gc<crate::GlobalNamespace::BitMaskSparse>,
        }
        consts {
            kBitCount: i32 = 32768i32;
            kHashBits: i32 = 14i32;
            kHashCount: i32 = 1i32;
            kToStringPrefix: &'static str = "[BeatmapLevelMask ";
            kToStringSuffix: &'static str = "]";
        }
        methods {
            inst fn AddLevel(state: __il::Gc<__il::Il2CppString>);
            inst fn Contains(state: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Equals_BeatmapLevelMask0(other: __il::Gc<crate::GlobalNamespace::BeatmapLevelMask>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_HashSet_1_2(levelSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>);
            ctor fn New_Il2CppString1(level: __il::Gc<__il::Il2CppString>);
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_HashSet_1_2(levelSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn _ctor_Il2CppString1(level: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
