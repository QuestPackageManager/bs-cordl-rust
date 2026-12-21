use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+ThreadSafeStore_2")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "ThreadSafeStore`2", feature = "Newtonsoft+Json+Utilities+ThreadSafeStore_2")]
    class ThreadSafeStore_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub _concurrentStore: __il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2<TKey, TValue>>,
            pub _creator: __il::Gc<crate::System::Func_2<TKey, TValue>>,
        }
        methods {
            inst fn Get(key: TKey) -> TValue;
            ctor fn New(creator: __il::Gc<crate::System::Func_2<TKey, TValue>>);
            inst fn _ctor(creator: __il::Gc<crate::System::Func_2<TKey, TValue>>) = ".ctor";
        }
    }
}
