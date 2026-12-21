use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+V256DebugView")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "V256DebugView", feature = "Unity+Burst+Intrinsics+V256DebugView")]
    class V256DebugView: __il::Il2CppObject {
        fields {
            pub m_Value: crate::Unity::Burst::Intrinsics::v256,
        }
        methods {
            ctor fn New(value: crate::Unity::Burst::Intrinsics::v256);
            inst fn _ctor(value: crate::Unity::Burst::Intrinsics::v256) = ".ctor";
            inst fn get_Byte() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Double() -> __il::Gc<__il::Il2CppArray<f64>>;
            inst fn get_Float() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn get_SByte() -> __il::Gc<__il::Il2CppArray<i8>>;
            inst fn get_SInt() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_SLong() -> __il::Gc<__il::Il2CppArray<i64>>;
            inst fn get_SShort() -> __il::Gc<__il::Il2CppArray<i16>>;
            inst fn get_UInt() -> __il::Gc<__il::Il2CppArray<u32>>;
            inst fn get_ULong() -> __il::Gc<__il::Il2CppArray<u64>>;
            inst fn get_UShort() -> __il::Gc<__il::Il2CppArray<u16>>;
        }
    }
}
