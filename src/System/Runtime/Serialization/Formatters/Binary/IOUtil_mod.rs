use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+IOUtil")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "IOUtil", feature = "System+Runtime+Serialization+Formatters+Binary+IOUtil")]
    class IOUtil: __il::Il2CppObject {
        methods {
            static fn FlagTest(flag: crate::System::Runtime::Serialization::Formatters::Binary::MessageEnum, target: crate::System::Runtime::Serialization::Formatters::Binary::MessageEnum) -> bool;
            static fn WriteStringWithCode(value: __il::Gc<__il::Il2CppString>, sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            static fn WriteWithCode(_cordl_type: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>, sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
        }
    }
}
