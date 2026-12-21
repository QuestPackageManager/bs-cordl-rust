use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapDebuggerTypeProxy_2"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMapDebuggerTypeProxy`2", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapDebuggerTypeProxy_2")]
    class UnsafeParallelHashMapDebuggerTypeProxy_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub m_Target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2<TKey, TValue>,
        }
        methods {
            ctor fn New(target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2<TKey, TValue>);
            inst fn _ctor(target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2<TKey, TValue>) = ".ctor";
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::Pair_2<TKey, TValue>>>;
        }
    }
}
