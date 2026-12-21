use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UnsafeQueueBlockPool")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnsafeQueueBlockPool", feature = "Unity+Collections+UnsafeQueueBlockPool")]
    class UnsafeQueueBlockPool: __il::Il2CppObject {
        methods {
            static fn AppDomainOnDomainUnload();
            static fn GetQueueBlockPool() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            static fn OnDomainUnload(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::EventArgs>);
            inst fn _ctor() = ".ctor";
        }
    }
}
