use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyName")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyName", feature = "System+Reflection+AssemblyName")]
    class AssemblyName: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
            crate::System::Runtime::InteropServices::_AssemblyName,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub codebase: __il::Gc<__il::Il2CppString>,
            pub major: i32,
            pub minor: i32,
            pub build: i32,
            pub revision: i32,
            pub cultureinfo: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub flags: crate::System::Reflection::AssemblyNameFlags,
            pub hashalg: crate::System::Configuration::Assemblies::AssemblyHashAlgorithm,
            pub keypair: __il::Gc<crate::System::Reflection::StrongNameKeyPair>,
            pub publicKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub keyToken: __il::Gc<__il::Il2CppArray<u8>>,
            pub versioncompat: crate::System::Configuration::Assemblies::AssemblyVersionCompatibility,
            pub version: __il::Gc<crate::System::Version>,
            pub processor_architecture: crate::System::Reflection::ProcessorArchitecture,
            pub contentType: crate::System::Reflection::AssemblyContentType,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn ComputePublicKeyToken() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Create(assembly: __il::Gc<crate::System::Reflection::Assembly>, fillCodebase: bool) -> __il::Gc<crate::System::Reflection::AssemblyName>;
            inst fn FillName(native: __il::Gc<__il::Il2CppObject>, codeBase: __il::Gc<__il::Il2CppString>, addVersion: bool, addPublickey: bool, defaultToken: bool, assemblyRef: bool);
            static fn GetNativeName(assembly_ptr: crate::System::IntPtr) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetPublicKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetPublicKeyToken() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn InternalGetPublicKeyToken() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(assemblyName: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext2(si: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, sc: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            static fn ParseAssemblyName(name: crate::System::IntPtr, aname: __il::ByRefMut<crate::Mono::MonoAssemblyName>, is_version_definited: __il::ByRefMut<bool>, is_token_defined: __il::ByRefMut<bool>) -> bool;
            inst fn SetPublicKey(publicKey: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(assemblyName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(si: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, sc: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_CultureInfo() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_Flags() -> crate::System::Reflection::AssemblyNameFlags;
            inst fn get_FullName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsPublicKeyValid() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> __il::Gc<crate::System::Version>;
            static fn get_public_token(token: __il::Gc<__il::Il2CppObject>, pubkey: __il::Gc<__il::Il2CppObject>, len: i32);
            inst fn set_CultureInfo(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn set_Flags(value: crate::System::Reflection::AssemblyNameFlags);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Version(value: __il::Gc<crate::System::Version>);
        }
    }
}
