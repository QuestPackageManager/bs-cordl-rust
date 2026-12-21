use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleMemoryPool_1")]
cordl_type! {
    #[il2cpp("", "SimpleMemoryPool`1", feature = "SimpleMemoryPool_1")]
    class SimpleMemoryPool_1<T>: __il::Il2CppObject {
        fields {
            pub _activeElements: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<T>>,
            pub _inactiveElements: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub _createNewItemFunc: __il::Gc<crate::System::Func_1<T>>,
        }
        methods {
            inst fn Despawn(item: T);
            ctor fn New(startCapacity: i32, createNewItemFunc: __il::Gc<crate::System::Func_1<T>>);
            inst fn Spawn() -> T;
            inst fn _ctor(startCapacity: i32, createNewItemFunc: __il::Gc<crate::System::Func_1<T>>) = ".ctor";
            inst fn get_items() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
        }
    }
}
