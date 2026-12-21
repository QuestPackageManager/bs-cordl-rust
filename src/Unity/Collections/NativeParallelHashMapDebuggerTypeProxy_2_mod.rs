use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeParallelHashMapDebuggerTypeProxy_2")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeParallelHashMapDebuggerTypeProxy`2", feature = "Unity+Collections+NativeParallelHashMapDebuggerTypeProxy_2")]
    class NativeParallelHashMapDebuggerTypeProxy_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub m_Target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2<TKey, TValue>,
        }
        methods {
            ctor fn New_NativeParallelHashMap_2_0(target: crate::Unity::Collections::NativeParallelHashMap_2<TKey, TValue>);
            ctor fn New_NativeParallelHashMap_2_ReadOnly1(target: crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<TKey, TValue>);
            inst fn _ctor_NativeParallelHashMap_2_0(target: crate::Unity::Collections::NativeParallelHashMap_2<TKey, TValue>) = ".ctor";
            inst fn _ctor_NativeParallelHashMap_2_ReadOnly1(target: crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<TKey, TValue>) = ".ctor";
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::Pair_2<TKey, TValue>>>;
        }
    }
}
