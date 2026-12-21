use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Exceptions+UnknownResourceProviderException"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Exceptions", "UnknownResourceProviderException", feature = "UnityEngine+ResourceManagement+Exceptions+UnknownResourceProviderException")]
    class UnknownResourceProviderException: crate::UnityEngine::ResourceManagement::Exceptions::ResourceManagerException {
        fields {
            pub _Location_k__BackingField: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>,
        }
        methods {
            ctor fn New_1();
            ctor fn New_IResourceLocation0(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            ctor fn New_Il2CppString2(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext4(message: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_IResourceLocation0(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) = ".ctor";
            inst fn _ctor_Il2CppString2(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext4(message: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Location() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Location(value: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
        }
    }
}
