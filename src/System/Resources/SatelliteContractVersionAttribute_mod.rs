use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+SatelliteContractVersionAttribute")]
cordl_type! {
    #[il2cpp("System.Resources", "SatelliteContractVersionAttribute", feature = "System+Resources+SatelliteContractVersionAttribute")]
    class SatelliteContractVersionAttribute: crate::System::Attribute {
        fields {
            pub _Version_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(version: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(version: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Version() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
