use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AsyncOperation")]
cordl_type! {
    #[il2cpp("UnityEngine", "AsyncOperation", feature = "UnityEngine+AsyncOperation")]
    class AsyncOperation: crate::UnityEngine::YieldInstruction {
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_completeCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::AsyncOperation>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+AsyncOperation+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::AsyncOperation_BindingsMarshaller;
        }
        methods {
            virtual(1) fn Finalize();
            static fn InternalDestroy(ptr: crate::System::IntPtr);
            static fn InternalSetManagedObject(ptr: crate::System::IntPtr, _cordl_self: __il::Gc<crate::UnityEngine::AsyncOperation>);
            inst fn InvokeCompletionEvent();
            ctor fn New_0();
            ctor fn New_IntPtr1(ptr: crate::System::IntPtr);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IntPtr1(ptr: crate::System::IntPtr) = ".ctor";
            inst fn add_completed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::AsyncOperation>>>);
            inst fn get_allowSceneActivation() -> bool;
            static fn get_allowSceneActivation_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isDone() -> bool;
            static fn get_isDone_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_progress() -> f32;
            static fn get_progress_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn remove_completed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::AsyncOperation>>>);
            inst fn set_allowSceneActivation(value: bool);
            static fn set_allowSceneActivation_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_priority(value: i32);
            static fn set_priority_Injected(_unity_self: crate::System::IntPtr, value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AsyncOperation+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "AsyncOperation/BindingsMarshaller", feature = "UnityEngine+AsyncOperation+BindingsMarshaller")]
    class AsyncOperation_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToManaged(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::AsyncOperation>;
            static fn ConvertToNative(asyncOperation: __il::Gc<crate::UnityEngine::AsyncOperation>) -> crate::System::IntPtr;
        }
    }
}
