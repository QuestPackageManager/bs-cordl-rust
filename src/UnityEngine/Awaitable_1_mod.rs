use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Awaitable_1")]
cordl_type! {
    #[il2cpp("UnityEngine", "Awaitable`1", feature = "UnityEngine+Awaitable_1")]
    class Awaitable_1<T>: __il::Il2CppObject {
        fields {
            pub _awaitable: __il::Gc<crate::UnityEngine::Awaitable>,
            pub _result: T,
        }
        methods {
            static fn GetManaged() -> __il::Gc<crate::UnityEngine::Awaitable_1<T>>;
            ctor fn New();
            inst fn SetExceptionAndRaiseContinuation(exception: __il::Gc<crate::System::Exception>);
            inst fn SetResultAndRaiseContinuation(result: T);
            inst fn _ctor() = ".ctor";
        }
    }
}
