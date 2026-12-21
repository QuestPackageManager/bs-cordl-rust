use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Ping")]
cordl_type! {
    #[il2cpp("UnityEngine", "Ping", feature = "UnityEngine+Ping")]
    class Ping: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+Ping+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Ping_BindingsMarshaller;
        }
        methods {
            inst fn DestroyPing();
            virtual(1) fn Finalize();
            static fn Internal_Create(address: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn Internal_Create_Injected(address: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            inst fn Internal_IsDone() -> bool;
            static fn Internal_IsDone_Injected(_unity_self: crate::System::IntPtr) -> bool;
            ctor fn New(address: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(address: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_isDone() -> bool;
            inst fn get_time() -> i32;
            static fn get_time_Injected(_unity_self: crate::System::IntPtr) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Ping+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "Ping/BindingsMarshaller", feature = "UnityEngine+Ping+BindingsMarshaller")]
    class Ping_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(ping: __il::Gc<crate::UnityEngine::Ping>) -> crate::System::IntPtr;
        }
    }
}
