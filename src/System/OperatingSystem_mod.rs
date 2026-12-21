use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+OperatingSystem")]
cordl_type! {
    #[il2cpp("System", "OperatingSystem", feature = "System+OperatingSystem")]
    class OperatingSystem: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _version: __il::Gc<crate::System::Version>,
            pub _platform: crate::System::PlatformID,
            pub _servicePack: __il::Gc<__il::Il2CppString>,
            pub _versionString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Il2CppString1(platform: crate::System::PlatformID, version: __il::Gc<crate::System::Version>, servicePack: __il::Gc<__il::Il2CppString>);
            ctor fn New_PlatformID_Version0(platform: crate::System::PlatformID, version: __il::Gc<crate::System::Version>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppString1(platform: crate::System::PlatformID, version: __il::Gc<crate::System::Version>, servicePack: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_PlatformID_Version0(platform: crate::System::PlatformID, version: __il::Gc<crate::System::Version>) = ".ctor";
            inst fn get_Platform() -> crate::System::PlatformID;
            inst fn get_Version() -> __il::Gc<crate::System::Version>;
            inst fn get_VersionString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
