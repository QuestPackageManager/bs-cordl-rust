use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryObjectWithMapTyped"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryObjectWithMapTyped", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryObjectWithMapTyped")]
    class BinaryObjectWithMapTyped: __il::Il2CppObject {
        fields {
            pub binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum,
            pub objectId: i32,
            pub name: __il::Gc<__il::Il2CppString>,
            pub numMembers: i32,
            pub memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub binaryTypeEnumA: __il::Gc<__il::Il2CppArray<crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum>>,
            pub typeInformationA: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub memberAssemIds: __il::Gc<__il::Il2CppArray<i32>>,
            pub assemId: i32,
        }
        methods {
            ctor fn New_0();
            ctor fn New_BinaryHeaderEnum1(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum);
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn Set(objectId: i32, name: __il::Gc<__il::Il2CppString>, numMembers: i32, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, binaryTypeEnumA: __il::Gc<__il::Il2CppArray<crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum>>, typeInformationA: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, memberAssemIds: __il::Gc<__il::Il2CppArray<i32>>, assemId: i32);
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_BinaryHeaderEnum1(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum) = ".ctor";
        }
    }
}
