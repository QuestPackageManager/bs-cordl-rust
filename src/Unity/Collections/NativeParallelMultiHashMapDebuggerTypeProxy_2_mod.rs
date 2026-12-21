use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeParallelMultiHashMapDebuggerTypeProxy_2")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeParallelMultiHashMapDebuggerTypeProxy`2", feature = "Unity+Collections+NativeParallelMultiHashMapDebuggerTypeProxy_2")]
    class NativeParallelMultiHashMapDebuggerTypeProxy_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub m_Target: crate::Unity::Collections::NativeParallelMultiHashMap_2<TKey, TValue>,
        }
        methods {
            ctor fn New(target: crate::Unity::Collections::NativeParallelMultiHashMap_2<TKey, TValue>);
            inst fn _ctor(target: crate::Unity::Collections::NativeParallelMultiHashMap_2<TKey, TValue>) = ".ctor";
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::ListPair_2<TKey, __il::Gc<crate::System::Collections::Generic::List_1<TValue>>>>>;
        }
    }
}
