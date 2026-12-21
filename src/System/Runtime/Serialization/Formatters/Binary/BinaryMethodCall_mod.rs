use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryMethodCall")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryMethodCall", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryMethodCall")]
    class BinaryMethodCall: __il::Il2CppObject {
        fields {
            pub methodName: __il::Gc<__il::Il2CppString>,
            pub typeName: __il::Gc<__il::Il2CppString>,
            pub args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub callContext: __il::Gc<__il::Il2CppObject>,
            pub argTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub bArgsPrimitive: bool,
            pub messageEnum: crate::System::Runtime::Serialization::Formatters::Binary::MessageEnum,
        }
        methods {
            inst fn Dump();
            ctor fn New();
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
