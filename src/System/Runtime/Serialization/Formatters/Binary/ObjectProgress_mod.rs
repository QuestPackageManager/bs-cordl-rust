use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ObjectProgress")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ObjectProgress", feature = "System+Runtime+Serialization+Formatters+Binary+ObjectProgress")]
    class ObjectProgress: __il::Il2CppObject {
        fields {
            pub isInitial: bool,
            pub count: i32,
            pub expectedType: crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum,
            pub expectedTypeInformation: __il::Gc<__il::Il2CppObject>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub objectTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalObjectTypeE,
            pub memberTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalMemberTypeE,
            pub memberValueEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalMemberValueE,
            pub dtType: __il::Gc<crate::System::Type>,
            pub numItems: i32,
            pub binaryTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum,
            pub typeInformation: __il::Gc<__il::Il2CppObject>,
            pub nullCount: i32,
            pub memberLength: i32,
            pub binaryTypeEnumA: __il::Gc<__il::Il2CppArray<crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum>>,
            pub typeInformationA: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>,
        }
        methods {
            inst fn ArrayCountIncrement(value: i32);
            inst fn GetNext(outBinaryTypeEnum: __il::ByRefMut<crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum>, outTypeInformation: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn Init();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
