use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryCrossAppDomainAssembly"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryCrossAppDomainAssembly", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryCrossAppDomainAssembly")]
    class BinaryCrossAppDomainAssembly: __il::Il2CppObject {
        fields {
            pub assemId: i32,
            pub assemblyIndex: i32,
        }
        methods {
            inst fn Dump();
            ctor fn New();
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn _ctor() = ".ctor";
        }
    }
}
