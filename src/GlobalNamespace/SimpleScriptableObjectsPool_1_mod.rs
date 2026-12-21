use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleScriptableObjectsPool_1")]
cordl_type! {
    #[il2cpp("", "SimpleScriptableObjectsPool`1", feature = "SimpleScriptableObjectsPool_1")]
    class SimpleScriptableObjectsPool_1<T>: __il::Il2CppObject {
        fields {
            pub _pool: __il::Gc<crate::System::Collections::Generic::Queue_1<T>>,
        }
        methods {
            inst fn Despawn(item: T);
            inst fn Destroy();
            ctor fn New();
            inst fn Spawn() -> T;
            inst fn _ctor() = ".ctor";
        }
    }
}
