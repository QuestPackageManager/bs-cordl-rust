use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+BindingsAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "BindingsAllocator", feature = "UnityEngine+Bindings+BindingsAllocator")]
    class BindingsAllocator: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Bindings+BindingsAllocator+NativeOwnedMemory")]
            pub NativeOwnedMemory = crate::UnityEngine::Bindings::BindingsAllocator_NativeOwnedMemory;
        }
        methods {
            static fn Free(ptr: __il::Gc<__il::Il2CppObject>);
            static fn FreeNativeOwnedMemory(ptr: __il::Gc<__il::Il2CppObject>);
            static fn GetNativeOwnedDataPointer(ptr: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Bindings+BindingsAllocator+NativeOwnedMemory")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "BindingsAllocator/NativeOwnedMemory", feature = "UnityEngine+Bindings+BindingsAllocator+NativeOwnedMemory")]
    struct BindingsAllocator_NativeOwnedMemory {
        fields {
            pub data: __il::Gc<__il::Il2CppObject>,
        }
    }
}
