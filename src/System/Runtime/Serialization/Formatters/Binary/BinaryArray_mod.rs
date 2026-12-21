use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryArray")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryArray", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryArray")]
    class BinaryArray: __il::Il2CppObject {
        fields {
            pub objectId: i32,
            pub rank: i32,
            pub lengthA: __il::Gc<__il::Il2CppArray<i32>>,
            pub lowerBoundA: __il::Gc<__il::Il2CppArray<i32>>,
            pub binaryTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum,
            pub typeInformation: __il::Gc<__il::Il2CppObject>,
            pub assemId: i32,
            pub binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum,
            pub binaryArrayTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryArrayTypeEnum,
        }
        methods {
            ctor fn New_0();
            ctor fn New_BinaryHeaderEnum1(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum);
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn Set(objectId: i32, rank: i32, lengthA: __il::Gc<__il::Il2CppArray<i32>>, lowerBoundA: __il::Gc<__il::Il2CppArray<i32>>, binaryTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum, typeInformation: __il::Gc<__il::Il2CppObject>, binaryArrayTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryArrayTypeEnum, assemId: i32);
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_BinaryHeaderEnum1(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum) = ".ctor";
        }
    }
}
