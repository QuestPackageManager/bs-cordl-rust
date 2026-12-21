use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryAssembly")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryAssembly", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryAssembly")]
    class BinaryAssembly: __il::Il2CppObject {
        fields {
            pub assemId: i32,
            pub assemblyString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Dump();
            ctor fn New();
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn Set(assemId: i32, assemblyString: __il::Gc<__il::Il2CppString>);
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
