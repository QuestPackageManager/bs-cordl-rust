use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Proxies+ProxyAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Proxies", "ProxyAttribute", feature = "System+Runtime+Remoting+Proxies+ProxyAttribute")]
    class ProxyAttribute: crate::System::Attribute {
        implements {
            crate::System::Runtime::Remoting::Contexts::IContextAttribute,
        }
        methods {
            virtual(9) fn CreateInstance(serverType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::MarshalByRefObject>;
            virtual(10) fn CreateProxy(objRef: __il::Gc<crate::System::Runtime::Remoting::ObjRef>, serverType: __il::Gc<crate::System::Type>, serverObject: __il::Gc<__il::Il2CppObject>, serverContext: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>) -> __il::Gc<crate::System::Runtime::Remoting::Proxies::RealProxy>;
            inst fn GetPropertiesForNewContext(msg: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>);
            inst fn IsContextOK(ctx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>, msg: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> bool;
        }
    }
}
