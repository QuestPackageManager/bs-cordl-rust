use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+MissingSatelliteAssemblyException")]
cordl_type! {
    #[il2cpp("System.Resources", "MissingSatelliteAssemblyException", feature = "System+Resources+MissingSatelliteAssemblyException")]
    class MissingSatelliteAssemblyException: crate::System::SystemException {
        fields {
            pub _cultureName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppString1(message: __il::Gc<__il::Il2CppString>, cultureName: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString1(message: __il::Gc<__il::Il2CppString>, cultureName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
