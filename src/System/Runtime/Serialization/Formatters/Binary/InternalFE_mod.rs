use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+InternalFE")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "InternalFE", feature = "System+Runtime+Serialization+Formatters+Binary+InternalFE")]
    class InternalFE: __il::Il2CppObject {
        fields {
            pub FEtypeFormat: crate::System::Runtime::Serialization::Formatters::FormatterTypeStyle,
            pub FEassemblyFormat: crate::System::Runtime::Serialization::Formatters::FormatterAssemblyStyle,
            pub FEsecurityLevel: crate::System::Runtime::Serialization::Formatters::TypeFilterLevel,
            pub FEserializerTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalSerializerTypeE,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
