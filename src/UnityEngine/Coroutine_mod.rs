use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Coroutine")]
cordl_type! {
    #[il2cpp("UnityEngine", "Coroutine", feature = "UnityEngine+Coroutine")]
    class Coroutine: crate::UnityEngine::YieldInstruction {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+Coroutine+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Coroutine_BindingsMarshaller;
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            static fn ReleaseCoroutine(ptr: crate::System::IntPtr);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Coroutine+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "Coroutine/BindingsMarshaller", feature = "UnityEngine+Coroutine+BindingsMarshaller")]
    class Coroutine_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(coroutine: __il::Gc<crate::UnityEngine::Coroutine>) -> crate::System::IntPtr;
        }
    }
}
