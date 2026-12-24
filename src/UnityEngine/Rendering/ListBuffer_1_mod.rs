use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ListBuffer_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ListBuffer`1", feature = "UnityEngine+Rendering+ListBuffer_1")]
    struct ListBuffer_1<T> {
        fields {
            pub m_BufferPtr: __il::Gc<__il::Il2CppObject>,
            pub m_Capacity: i32,
            pub m_CountPtr: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn CopyTo(dstBuffer: __il::Gc<__il::Il2CppObject>, startDstIndex: i32, copyCount: i32);
            inst fn GetUnchecked(index: __il::ByRef<i32>) -> T as __il::ByRefMut<T>;
            inst fn TryAdd(value: __il::ByRef<T>) -> bool;
            inst fn TryCopyFrom(srcPtr: __il::Gc<__il::Il2CppObject>, count: i32) -> bool;
            inst fn TryCopyTo(other: crate::UnityEngine::Rendering::ListBuffer_1<T>) -> bool;
            inst fn _ctor(bufferPtr: __il::Gc<__il::Il2CppObject>, countPtr: __il::Gc<__il::Il2CppObject>, capacity: i32) = ".ctor";
            inst fn get_BufferPtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_Item(index: __il::ByRef<i32>) -> T as __il::ByRefMut<T>;
        }
    }
}
