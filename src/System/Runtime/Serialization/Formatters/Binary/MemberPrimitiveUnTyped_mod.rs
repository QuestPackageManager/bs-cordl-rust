use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+MemberPrimitiveUnTyped"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "MemberPrimitiveUnTyped", feature = "System+Runtime+Serialization+Formatters+Binary+MemberPrimitiveUnTyped")]
    class MemberPrimitiveUnTyped: __il::Il2CppObject {
        fields {
            pub typeInformation: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE,
            pub value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Dump();
            ctor fn New();
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn Set_Il2CppObject0(typeInformation: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE, value: __il::Gc<__il::Il2CppObject>) = "Set";
            inst fn Set_InternalPrimitiveTypeE1(typeInformation: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE) = "Set";
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
