use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+ObjRef")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "ObjRef", feature = "System+Runtime+Remoting+ObjRef")]
    class ObjRef: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IObjectReference,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub channel_info: __il::Gc<crate::System::Runtime::Remoting::IChannelInfo>,
            pub uri: __il::Gc<__il::Il2CppString>,
            pub typeInfo: __il::Gc<crate::System::Runtime::Remoting::IRemotingTypeInfo>,
            pub envoyInfo: __il::Gc<crate::System::Runtime::Remoting::IEnvoyInfo>,
            pub flags: i32,
            pub _serverType: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn DeserializeInTheCurrentDomain(domainId: i32, tInfo: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Runtime::Remoting::ObjRef>;
            virtual(13) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(14) fn GetRealObject(context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_0();
            ctor fn New_Il2CppString_IChannelInfo1(uri: __il::Gc<__il::Il2CppString>, cinfo: __il::Gc<crate::System::Runtime::Remoting::IChannelInfo>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Type_Il2CppString_Il2CppObject2(_cordl_type: __il::Gc<crate::System::Type>, url: __il::Gc<__il::Il2CppString>, remoteChannelData: __il::Gc<__il::Il2CppObject>);
            inst fn SerializeType() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn UpdateChannelInfo();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_IChannelInfo1(uri: __il::Gc<__il::Il2CppString>, cinfo: __il::Gc<crate::System::Runtime::Remoting::IChannelInfo>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_Type_Il2CppString_Il2CppObject2(_cordl_type: __il::Gc<crate::System::Type>, url: __il::Gc<__il::Il2CppString>, remoteChannelData: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(6) fn get_ChannelInfo() -> __il::Gc<crate::System::Runtime::Remoting::IChannelInfo>;
            virtual(7) fn get_EnvoyInfo() -> __il::Gc<crate::System::Runtime::Remoting::IEnvoyInfo>;
            inst fn get_IsReferenceToWellKnow() -> bool;
            inst fn get_ServerType() -> __il::Gc<crate::System::Type>;
            virtual(9) fn get_TypeInfo() -> __il::Gc<crate::System::Runtime::Remoting::IRemotingTypeInfo>;
            virtual(11) fn get_URI() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn set_EnvoyInfo(value: __il::Gc<crate::System::Runtime::Remoting::IEnvoyInfo>);
            virtual(10) fn set_TypeInfo(value: __il::Gc<crate::System::Runtime::Remoting::IRemotingTypeInfo>);
            virtual(12) fn set_URI(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
