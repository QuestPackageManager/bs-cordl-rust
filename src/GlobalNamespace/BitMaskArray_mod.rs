use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BitMaskArray")]
cordl_type! {
    #[il2cpp("", "BitMaskArray", feature = "BitMaskArray")]
    class BitMaskArray: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBitMask_1<__il::Gc<crate::GlobalNamespace::BitMaskArray>>,
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<__il::Gc<crate::GlobalNamespace::BitMaskArray>>,
        }
        fields {
            pub _bitCount_k__BackingField: i32,
            pub _data: __il::Gc<__il::Il2CppArray<u64>>,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Equals(other: __il::Gc<crate::GlobalNamespace::BitMaskArray>) -> bool;
            inst fn GetBits(offset: i32, count: i32) -> u64;
            ctor fn New(bitCount: i32);
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn SetBits(offset: i32, bits: u64) -> __il::Gc<crate::GlobalNamespace::BitMaskArray>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(bitCount: i32) = ".ctor";
            inst fn get_bitCount() -> i32;
        }
    }
}
