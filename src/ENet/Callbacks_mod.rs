use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+Callbacks")]
cordl_type! {
    #[il2cpp("ENet", "Callbacks", feature = "ENet+Callbacks")]
    class Callbacks: __il::Il2CppObject {
        fields {
            pub nativeCallbacks: crate::ENet::ENetCallbacks,
        }
        methods {
            ctor fn New(allocCallback: __il::Gc<crate::ENet::AllocCallback>, freeCallback: __il::Gc<crate::ENet::FreeCallback>, noMemoryCallback: __il::Gc<crate::ENet::NoMemoryCallback>);
            inst fn _ctor(allocCallback: __il::Gc<crate::ENet::AllocCallback>, freeCallback: __il::Gc<crate::ENet::FreeCallback>, noMemoryCallback: __il::Gc<crate::ENet::NoMemoryCallback>) = ".ctor";
            inst fn get_NativeData() -> crate::ENet::ENetCallbacks;
            inst fn set_NativeData(value: crate::ENet::ENetCallbacks);
        }
    }
}
