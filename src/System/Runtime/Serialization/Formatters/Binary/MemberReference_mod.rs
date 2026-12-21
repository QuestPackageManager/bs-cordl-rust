use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+MemberReference")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "MemberReference", feature = "System+Runtime+Serialization+Formatters+Binary+MemberReference")]
    class MemberReference: __il::Il2CppObject {
        fields {
            pub idRef: i32,
        }
        methods {
            inst fn Dump();
            ctor fn New();
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn Set(idRef: i32);
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
