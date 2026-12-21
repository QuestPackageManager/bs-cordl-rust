use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ObjectListPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ObjectListPool`1", feature = "UnityEngine+UIElements+ObjectListPool_1")]
    class ObjectListPool_1<T>: __il::Il2CppObject {
        methods {
            static fn Get() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            static fn Release(elements: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
        }
    }
}
