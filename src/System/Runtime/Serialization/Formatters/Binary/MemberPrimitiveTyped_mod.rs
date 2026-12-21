use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+MemberPrimitiveTyped")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "MemberPrimitiveTyped", feature = "System+Runtime+Serialization+Formatters+Binary+MemberPrimitiveTyped")]
    class MemberPrimitiveTyped: __il::Il2CppObject {
        fields {
            pub primitiveTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE,
            pub value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Dump();
            ctor fn New();
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn Set(primitiveTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE, value: __il::Gc<__il::Il2CppObject>);
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
