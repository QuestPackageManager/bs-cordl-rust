use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+BitField32DebugView")]
cordl_type! {
    #[il2cpp("Unity.Collections", "BitField32DebugView", feature = "Unity+Collections+BitField32DebugView")]
    class BitField32DebugView: __il::Il2CppObject {
        fields {
            pub BitField: crate::Unity::Collections::BitField32,
        }
        methods {
            ctor fn New(bitfield: crate::Unity::Collections::BitField32);
            inst fn _ctor(bitfield: crate::Unity::Collections::BitField32) = ".ctor";
            inst fn get_Bits() -> __il::Gc<__il::Il2CppArray<bool>>;
        }
    }
}
