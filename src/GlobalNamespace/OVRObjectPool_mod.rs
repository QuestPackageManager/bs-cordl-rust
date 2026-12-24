use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRObjectPool")]
cordl_type! {
    #[il2cpp("", "OVRObjectPool", feature = "OVRObjectPool")]
    class OVRObjectPool: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRObjectPool+DictionaryScope_2")]
            pub DictionaryScope_2<TKey, TValue> = crate::GlobalNamespace::OVRObjectPool_DictionaryScope_2<TKey, TValue>;
            #[cfg(feature = "OVRObjectPool+HashSetScope_1")]
            pub HashSetScope_1<T> = crate::GlobalNamespace::OVRObjectPool_HashSetScope_1<T>;
            #[cfg(feature = "OVRObjectPool+IPoolObject")]
            IPoolObject = crate::GlobalNamespace::OVRObjectPool_IPoolObject;
            #[cfg(feature = "OVRObjectPool+ItemScope_1")]
            pub ItemScope_1<T> = crate::GlobalNamespace::OVRObjectPool_ItemScope_1<T>;
            #[cfg(feature = "OVRObjectPool+ListScope_1")]
            pub ListScope_1<T> = crate::GlobalNamespace::OVRObjectPool_ListScope_1<T>;
            #[cfg(feature = "OVRObjectPool+QueueScope_1")]
            pub QueueScope_1<T> = crate::GlobalNamespace::OVRObjectPool_QueueScope_1<T>;
            #[cfg(feature = "OVRObjectPool+StackScope_1")]
            pub StackScope_1<T> = crate::GlobalNamespace::OVRObjectPool_StackScope_1<T>;
            #[cfg(feature = "OVRObjectPool+Storage_1")]
            pub Storage_1<T> = crate::GlobalNamespace::OVRObjectPool_Storage_1<T>;
            #[cfg(feature = "OVRObjectPool+TaskScope_1")]
            pub TaskScope_1<T> = crate::GlobalNamespace::OVRObjectPool_TaskScope_1<T>;
        }
        methods {
            static fn Dictionary<TKey, TValue>() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>;
            static fn Get<T>() -> T;
            static fn HashSet<T>() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>;
            static fn List_0<T>() -> __il::Gc<crate::System::Collections::Generic::List_1<T>> = "List";
            static fn List_IEnumerable_1_1<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::System::Collections::Generic::List_1<T>> = "List";
            static fn Queue<T>() -> __il::Gc<crate::System::Collections::Generic::Queue_1<T>>;
            static fn Return_HashSet_1_1<T>(set: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>) = "Return";
            static fn Return_Queue_1_3<T>(queue: __il::Gc<crate::System::Collections::Generic::Queue_1<T>>) = "Return";
            static fn Return_Stack_1_2<T>(stack: __il::Gc<crate::System::Collections::Generic::Stack_1<T>>) = "Return";
            static fn Return_T0<T>(obj: T) = "Return";
            static fn Stack<T>() -> __il::Gc<crate::System::Collections::Generic::Stack_1<T>>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRObjectPool+DictionaryScope_2")]
cordl_type! {
    #[il2cpp("", "OVRObjectPool/DictionaryScope`2", feature = "OVRObjectPool+DictionaryScope_2")]
    struct OVRObjectPool_DictionaryScope_2<TKey, TValue> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(dictionary: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRObjectPool+HashSetScope_1")]
cordl_type! {
    #[il2cpp("", "OVRObjectPool/HashSetScope`1", feature = "OVRObjectPool+HashSetScope_1")]
    struct OVRObjectPool_HashSetScope_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _set: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(set: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::HashSet_1<T>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRObjectPool+IPoolObject")]
cordl_type! {
    #[il2cpp("", "OVRObjectPool/IPoolObject", feature = "OVRObjectPool+IPoolObject")]
    interface OVRObjectPool_IPoolObject, contract = OVRObjectPool_IPoolObject_Methods {
        methods {
            virtual(0) fn OnGet();
            virtual(1) fn OnReturn();
        }
    }
}
#[cfg(feature = "cordl_class_OVRObjectPool+ItemScope_1")]
cordl_type! {
    #[il2cpp("", "OVRObjectPool/ItemScope`1", feature = "OVRObjectPool+ItemScope_1")]
    struct OVRObjectPool_ItemScope_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _item: T,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(item: __il::ByRefMut<T>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRObjectPool+ListScope_1")]
cordl_type! {
    #[il2cpp("", "OVRObjectPool/ListScope`1", feature = "OVRObjectPool+ListScope_1")]
    struct OVRObjectPool_ListScope_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor_ByRefMut0(list: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<T>>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_ByRefMut1(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, list: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<T>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRObjectPool+QueueScope_1")]
cordl_type! {
    #[il2cpp("", "OVRObjectPool/QueueScope`1", feature = "OVRObjectPool+QueueScope_1")]
    struct OVRObjectPool_QueueScope_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _queue: __il::Gc<crate::System::Collections::Generic::Queue_1<T>>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(queue: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Queue_1<T>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRObjectPool+StackScope_1")]
cordl_type! {
    #[il2cpp("", "OVRObjectPool/StackScope`1", feature = "OVRObjectPool+StackScope_1")]
    struct OVRObjectPool_StackScope_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _stack: __il::Gc<crate::System::Collections::Generic::Stack_1<T>>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(stack: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Stack_1<T>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRObjectPool+Storage_1")]
cordl_type! {
    #[il2cpp("", "OVRObjectPool/Storage`1", feature = "OVRObjectPool+Storage_1")]
    class OVRObjectPool_Storage_1<T>: __il::Il2CppObject {
        methods {
            static fn Add(item: T) -> bool;
            static fn GetOrCreate() -> T;
            static fn Remove(item: T) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRObjectPool+TaskScope_1")]
cordl_type! {
    #[il2cpp("", "OVRObjectPool/TaskScope`1", feature = "OVRObjectPool+TaskScope_1")]
    struct OVRObjectPool_TaskScope_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _tasks: crate::GlobalNamespace::OVRObjectPool_ListScope_1<crate::GlobalNamespace::OVRTask_1<T>>,
            pub _results: crate::GlobalNamespace::OVRObjectPool_ListScope_1<T>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(tasks: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRTask_1<T>>>>, results: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<T>>>) = ".ctor";
        }
    }
}
