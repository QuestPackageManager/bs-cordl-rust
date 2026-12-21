use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeHashMapDebuggerTypeProxy_2")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeHashMapDebuggerTypeProxy`2", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeHashMapDebuggerTypeProxy_2")]
    class UnsafeHashMapDebuggerTypeProxy_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub Data: crate::Unity::Collections::LowLevel::Unsafe::HashMapHelper_1<TKey>,
        }
        methods {
            ctor fn New_UnsafeHashMap_2_0(target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeHashMap_2<TKey, TValue>);
            ctor fn New_UnsafeHashMap_2_ReadOnly1(target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeHashMap_2_ReadOnly<TKey, TValue>);
            inst fn _ctor_UnsafeHashMap_2_0(target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeHashMap_2<TKey, TValue>) = ".ctor";
            inst fn _ctor_UnsafeHashMap_2_ReadOnly1(target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeHashMap_2_ReadOnly<TKey, TValue>) = ".ctor";
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::Pair_2<TKey, TValue>>>;
        }
    }
}
