use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Proxies+TransparentProxy")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Proxies", "TransparentProxy", feature = "System+Runtime+Remoting+Proxies+TransparentProxy")]
    class TransparentProxy: __il::Il2CppObject {
        fields {
            pub _rp: __il::Gc<crate::System::Runtime::Remoting::Proxies::RealProxy>,
            pub _class: crate::Mono::RuntimeRemoteClassHandle,
            pub _custom_type_info: bool,
        }
        methods {
            inst fn GetProxyType() -> __il::Gc<crate::System::RuntimeType>;
            inst fn InCurrentContext() -> bool;
            inst fn LoadRemoteFieldNew(classPtr: crate::System::IntPtr, fieldPtr: crate::System::IntPtr) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn StoreRemoteField(classPtr: crate::System::IntPtr, fieldPtr: crate::System::IntPtr, arg: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_IsContextBoundObject() -> bool;
            inst fn get_TargetContext() -> __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>;
        }
    }
}
