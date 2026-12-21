use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Services+TrackingServices")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Services", "TrackingServices", feature = "System+Runtime+Remoting+Services+TrackingServices")]
    class TrackingServices: __il::Il2CppObject {
        methods {
            static fn NotifyDisconnectedObject(obj: __il::Gc<__il::Il2CppObject>);
            static fn NotifyMarshaledObject(obj: __il::Gc<__il::Il2CppObject>, _cordl_or: __il::Gc<crate::System::Runtime::Remoting::ObjRef>);
            static fn NotifyUnmarshaledObject(obj: __il::Gc<__il::Il2CppObject>, _cordl_or: __il::Gc<crate::System::Runtime::Remoting::ObjRef>);
        }
    }
}
