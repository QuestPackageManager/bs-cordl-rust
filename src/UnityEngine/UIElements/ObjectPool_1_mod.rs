use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ObjectPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ObjectPool`1", feature = "UnityEngine+UIElements+ObjectPool_1")]
    class ObjectPool_1<T>: __il::Il2CppObject {
        fields {
            pub m_Stack: __il::Gc<crate::System::Collections::Generic::Stack_1<T>>,
            pub m_MaxSize: i32,
            pub CreateFunc: __il::Gc<crate::System::Func_1<T>>,
        }
        methods {
            inst fn Get() -> T;
            ctor fn New(CreateFunc: __il::Gc<crate::System::Func_1<T>>, maxSize: i32);
            inst fn Release(element: T);
            inst fn Size() -> i32;
            inst fn _ctor(CreateFunc: __il::Gc<crate::System::Func_1<T>>, maxSize: i32) = ".ctor";
            inst fn get_maxSize() -> i32;
            inst fn set_maxSize(value: i32);
        }
    }
}
