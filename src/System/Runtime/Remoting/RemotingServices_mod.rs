use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+RemotingServices")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "RemotingServices", feature = "System+Runtime+Remoting+RemotingServices")]
    class RemotingServices: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Runtime+Remoting+RemotingServices+CACD")]
            pub CACD = crate::System::Runtime::Remoting::RemotingServices_CACD;
        }
        methods {
            static fn Connect_Il2CppObject1(classToProxy: __il::Gc<crate::System::Type>, url: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "Connect";
            static fn Connect_Type_Il2CppString0(classToProxy: __il::Gc<crate::System::Type>, url: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "Connect";
            static fn CreateClientActivatedServerIdentity(realObject: __il::Gc<crate::System::MarshalByRefObject>, objectType: __il::Gc<crate::System::Type>, objectUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Remoting::ClientActivatedIdentity>;
            static fn CreateClientProxyForContextBound(_cordl_type: __il::Gc<crate::System::Type>, activationAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn CreateClientProxy_ActivatedClientTypeEntry_Il2CppArray0(entry: __il::Gc<crate::System::Runtime::Remoting::ActivatedClientTypeEntry>, activationAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "CreateClientProxy";
            static fn CreateClientProxy_Type_Il2CppString_Il2CppArray1(objectType: __il::Gc<crate::System::Type>, url: __il::Gc<__il::Il2CppString>, activationAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "CreateClientProxy";
            static fn CreateClientProxy_WellKnownClientTypeEntry2(entry: __il::Gc<crate::System::Runtime::Remoting::WellKnownClientTypeEntry>) -> __il::Gc<__il::Il2CppObject> = "CreateClientProxy";
            static fn CreateContextBoundObjectIdentity(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Remoting::ClientActivatedIdentity>;
            static fn CreateWellKnownServerIdentity(objectType: __il::Gc<crate::System::Type>, objectUri: __il::Gc<__il::Il2CppString>, mode: crate::System::Runtime::Remoting::WellKnownObjectMode) -> __il::Gc<crate::System::Runtime::Remoting::ServerIdentity>;
            static fn DeserializeCallData(array: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppObject>;
            static fn DisposeIdentity(ident: __il::Gc<crate::System::Runtime::Remoting::Identity>);
            static fn FindInterfaceMethod(_cordl_type: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Reflection::MethodBase>;
            static fn GetClientChannelSinkChain(url: __il::Gc<__il::Il2CppString>, channelData: __il::Gc<__il::Il2CppObject>, objectUri: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
            static fn GetIdentityForUri(uri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Remoting::Identity>;
            static fn GetMessageTargetIdentity(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Identity>;
            static fn GetMethodBaseFromMethodMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>) -> __il::Gc<crate::System::Reflection::MethodBase>;
            static fn GetMethodBaseFromName(_cordl_type: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Reflection::MethodBase>;
            static fn GetNormalizedUri(uri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetObjectData(obj: __il::Gc<__il::Il2CppObject>, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            static fn GetOrCreateClientIdentity(objRef: __il::Gc<crate::System::Runtime::Remoting::ObjRef>, proxyType: __il::Gc<crate::System::Type>, clientProxy: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Runtime::Remoting::ClientIdentity>;
            static fn GetProxyForRemoteObject(objref: __il::Gc<crate::System::Runtime::Remoting::ObjRef>, classToProxy: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetRealProxy(proxy: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Runtime::Remoting::Proxies::RealProxy>;
            static fn GetRemoteObject(objRef: __il::Gc<crate::System::Runtime::Remoting::ObjRef>, proxyType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetServerTypeForUri(URI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            static fn GetVirtualMethod(_cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<crate::System::Reflection::MethodBase>;
            static fn InternalExecute(method: __il::Gc<crate::System::Reflection::MethodBase>, obj: __il::Gc<__il::Il2CppObject>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, out_args: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn InternalExecuteMessage(target: __il::Gc<crate::System::MarshalByRefObject>, reqMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage>;
            static fn IsOneWay(method: __il::Gc<crate::System::Reflection::MethodBase>) -> bool;
            static fn IsTransparentProxy(proxy: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn Marshal_Il2CppString_Type1(Obj: __il::Gc<crate::System::MarshalByRefObject>, ObjURI: __il::Gc<__il::Il2CppString>, RequestedType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Remoting::ObjRef> = "Marshal";
            static fn Marshal_MarshalByRefObject0(Obj: __il::Gc<crate::System::MarshalByRefObject>) -> __il::Gc<crate::System::Runtime::Remoting::ObjRef> = "Marshal";
            static fn NewUri() -> __il::Gc<__il::Il2CppString>;
            static fn RegisterInternalChannels();
            static fn RegisterServerIdentity(identity: __il::Gc<crate::System::Runtime::Remoting::ServerIdentity>);
            static fn RemoveAppNameFromUri(uri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn SerializeCallData(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn SerializeExceptionData(ex: __il::Gc<crate::System::Exception>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn SetMessageTargetIdentity(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, ident: __il::Gc<crate::System::Runtime::Remoting::Identity>);
            static fn Unmarshal_ObjRef0(objectRef: __il::Gc<crate::System::Runtime::Remoting::ObjRef>) -> __il::Gc<__il::Il2CppObject> = "Unmarshal";
            static fn Unmarshal__cordl_bool1(objectRef: __il::Gc<crate::System::Runtime::Remoting::ObjRef>, fRefine: bool) -> __il::Gc<__il::Il2CppObject> = "Unmarshal";
            static fn UpdateOutArgObject(pi: __il::Gc<crate::System::Reflection::ParameterInfo>, local: __il::Gc<__il::Il2CppObject>, remote: __il::Gc<__il::Il2CppObject>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Remoting+RemotingServices+CACD")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "RemotingServices/CACD", feature = "System+Runtime+Remoting+RemotingServices+CACD")]
    class RemotingServices_CACD: __il::Il2CppObject {
        fields {
            pub d: __il::Gc<__il::Il2CppObject>,
            pub c: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
