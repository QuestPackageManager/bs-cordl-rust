use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeBitArrayDebugView")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeBitArrayDebugView", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeBitArrayDebugView")]
    class UnsafeBitArrayDebugView: __il::Il2CppObject {
        fields {
            pub Data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeBitArray,
        }
        methods {
            ctor fn New(data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeBitArray);
            inst fn _ctor(data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeBitArray) = ".ctor";
            inst fn get_Bits() -> __il::Gc<__il::Il2CppArray<bool>>;
        }
    }
}
