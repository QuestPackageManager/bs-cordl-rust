use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeHashMapDebuggerTypeProxy_2")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeHashMapDebuggerTypeProxy`2", feature = "Unity+Collections+NativeHashMapDebuggerTypeProxy_2")]
    class NativeHashMapDebuggerTypeProxy_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub Data: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New_NativeHashMap_2_0(target: crate::Unity::Collections::NativeHashMap_2<TKey, TValue>);
            ctor fn New_NativeHashMap_2_ReadOnly1(target: crate::Unity::Collections::NativeHashMap_2_ReadOnly<TKey, TValue>);
            inst fn _ctor_NativeHashMap_2_0(target: crate::Unity::Collections::NativeHashMap_2<TKey, TValue>) = ".ctor";
            inst fn _ctor_NativeHashMap_2_ReadOnly1(target: crate::Unity::Collections::NativeHashMap_2_ReadOnly<TKey, TValue>) = ".ctor";
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::Pair_2<TKey, TValue>>>;
        }
    }
}
