use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+ManagedObjectStore_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "ManagedObjectStore`1", feature = "UnityEngine+UIElements+Layout+ManagedObjectStore_1")]
    class ManagedObjectStore_1<T>: __il::Il2CppObject {
        fields {
            pub m_ChunkSize: i32,
            pub m_Length: i32,
            pub m_Chunks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppArray<T>>>>,
            pub m_Free: __il::Gc<crate::System::Collections::Generic::Queue_1<i32>>,
        }
        methods {
            inst fn GetValue(index: i32) -> T;
            ctor fn New(chunkSize: i32);
            inst fn UpdateValue(index: __il::ByRefMut<i32>, value: T);
            inst fn _ctor(chunkSize: i32) = ".ctor";
        }
    }
}
