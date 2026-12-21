use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+BitField64DebugView")]
cordl_type! {
    #[il2cpp("Unity.Collections", "BitField64DebugView", feature = "Unity+Collections+BitField64DebugView")]
    class BitField64DebugView: __il::Il2CppObject {
        fields {
            pub Data: crate::Unity::Collections::BitField64,
        }
        methods {
            ctor fn New(data: crate::Unity::Collections::BitField64);
            inst fn _ctor(data: crate::Unity::Collections::BitField64) = ".ctor";
            inst fn get_Bits() -> __il::Gc<__il::Il2CppArray<bool>>;
        }
    }
}
