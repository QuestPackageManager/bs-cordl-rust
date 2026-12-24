use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Proxies+RealProxy")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Proxies", "RealProxy", feature = "System+Runtime+Remoting+Proxies+RealProxy")]
    class RealProxy: __il::Il2CppObject, contract = RealProxy_Methods {
        fields {
            pub class_to_proxy: __il::Gc<crate::System::Type>,
            pub _targetContext: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>,
            pub _server: __il::Gc<crate::System::MarshalByRefObject>,
            pub _targetDomainId: i32,
            pub _targetUri: __il::Gc<__il::Il2CppString>,
            pub _objectIdentity: __il::Gc<crate::System::Runtime::Remoting::Identity>,
            pub _objTP: __il::Gc<__il::Il2CppObject>,
            pub _stubData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn AttachServer(s: __il::Gc<crate::System::MarshalByRefObject>);
            inst fn GetAppDomainTarget() -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetProxiedType() -> __il::Gc<crate::System::Type>;
            virtual(7) fn GetTransparentProxy() -> __il::Gc<__il::Il2CppObject>;
            static fn InternalGetProxyType(transparentProxy: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Type>;
            virtual(6) fn InternalGetTransparentProxy(className: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            abstract(5) fn Invoke(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            ctor fn New_0();
            ctor fn New_Type1(classToProxy: __il::Gc<crate::System::Type>);
            ctor fn New_Type_ClientIdentity2(classToProxy: __il::Gc<crate::System::Type>, identity: __il::Gc<crate::System::Runtime::Remoting::ClientIdentity>);
            ctor fn New_Type_IntPtr_Il2CppObject3(classToProxy: __il::Gc<crate::System::Type>, stub: crate::System::IntPtr, stubData: __il::Gc<__il::Il2CppObject>);
            static fn PrivateInvoke(rp: __il::Gc<crate::System::Runtime::Remoting::Proxies::RealProxy>, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, exc: __il::ByRefMut<__il::Gc<crate::System::Exception>>, out_args: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn ProcessResponse(mrm: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage>, call: __il::Gc<crate::System::Runtime::Remoting::Messaging::MonoMethodMessage>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn SetTargetDomain(domainId: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Type1(classToProxy: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_Type_ClientIdentity2(classToProxy: __il::Gc<crate::System::Type>, identity: __il::Gc<crate::System::Runtime::Remoting::ClientIdentity>) = ".ctor";
            inst fn _ctor_Type_IntPtr_Il2CppObject3(classToProxy: __il::Gc<crate::System::Type>, stub: crate::System::IntPtr, stubData: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_ObjectIdentity() -> __il::Gc<crate::System::Runtime::Remoting::Identity>;
            inst fn set_ObjectIdentity(value: __il::Gc<crate::System::Runtime::Remoting::Identity>);
        }
    }
}
