use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Services+ITrackingHandler")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Services", "ITrackingHandler", feature = "System+Runtime+Remoting+Services+ITrackingHandler")]
    interface ITrackingHandler, contract = ITrackingHandler_Methods {
        methods {
            virtual(0) fn DisconnectedObject(obj: __il::Gc<__il::Il2CppObject>);
            virtual(1) fn MarshaledObject(obj: __il::Gc<__il::Il2CppObject>, _cordl_or: __il::Gc<crate::System::Runtime::Remoting::ObjRef>);
            virtual(2) fn UnmarshaledObject(obj: __il::Gc<__il::Il2CppObject>, _cordl_or: __il::Gc<crate::System::Runtime::Remoting::ObjRef>);
        }
    }
}
