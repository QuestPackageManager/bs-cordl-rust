use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+MessageEnd")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "MessageEnd", feature = "System+Runtime+Serialization+Formatters+Binary+MessageEnd")]
    class MessageEnd: __il::Il2CppObject {
        methods {
            inst fn Dump_0() = "Dump";
            inst fn Dump_Stream1(sout: __il::Gc<crate::System::IO::Stream>) = "Dump";
            ctor fn New();
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
