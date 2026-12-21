use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ObjectPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ObjectPool`1", feature = "UnityEngine+ProBuilder+ObjectPool_1")]
    class ObjectPool_1<T>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_IsDisposed: bool,
            pub m_Pool: __il::Gc<crate::System::Collections::Generic::Queue_1<T>>,
            pub desiredSize: i32,
            pub constructor: __il::Gc<crate::System::Func_1<T>>,
            pub destructor: __il::Gc<crate::System::Action_1<T>>,
        }
        methods {
            inst fn Dequeue() -> T;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn Empty();
            inst fn Enqueue(obj: T);
            ctor fn New(initialSize: i32, desiredSize: i32, constructor: __il::Gc<crate::System::Func_1<T>>, destructor: __il::Gc<crate::System::Action_1<T>>, lazyInitialization: bool);
            inst fn _ctor(initialSize: i32, desiredSize: i32, constructor: __il::Gc<crate::System::Func_1<T>>, destructor: __il::Gc<crate::System::Action_1<T>>, lazyInitialization: bool) = ".ctor";
        }
    }
}
