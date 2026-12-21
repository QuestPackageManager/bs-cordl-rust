use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ParseRecord")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ParseRecord", feature = "System+Runtime+Serialization+Formatters+Binary+ParseRecord")]
    class ParseRecord: __il::Il2CppObject {
        fields {
            pub PRparseTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalParseTypeE,
            pub PRobjectTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalObjectTypeE,
            pub PRarrayTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalArrayTypeE,
            pub PRmemberTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalMemberTypeE,
            pub PRmemberValueEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalMemberValueE,
            pub PRobjectPositionEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalObjectPositionE,
            pub PRname: __il::Gc<__il::Il2CppString>,
            pub PRvalue: __il::Gc<__il::Il2CppString>,
            pub PRvarValue: __il::Gc<__il::Il2CppObject>,
            pub PRkeyDt: __il::Gc<__il::Il2CppString>,
            pub PRdtType: __il::Gc<crate::System::Type>,
            pub PRdtTypeCode: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE,
            pub PRisEnum: bool,
            pub PRobjectId: i64,
            pub PRidRef: i64,
            pub PRarrayElementTypeString: __il::Gc<__il::Il2CppString>,
            pub PRarrayElementType: __il::Gc<crate::System::Type>,
            pub PRisArrayVariant: bool,
            pub PRarrayElementTypeCode: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE,
            pub PRrank: i32,
            pub PRlengthA: __il::Gc<__il::Il2CppArray<i32>>,
            pub PRpositionA: __il::Gc<__il::Il2CppArray<i32>>,
            pub PRlowerBoundA: __il::Gc<__il::Il2CppArray<i32>>,
            pub PRupperBoundA: __il::Gc<__il::Il2CppArray<i32>>,
            pub PRindexMap: __il::Gc<__il::Il2CppArray<i32>>,
            pub PRmemberIndex: i32,
            pub PRlinearlength: i32,
            pub PRrectangularMap: __il::Gc<__il::Il2CppArray<i32>>,
            pub PRisLowerBound: bool,
            pub PRtopId: i64,
            pub PRheaderId: i64,
            pub PRobjectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo>,
            pub PRisValueTypeFixup: bool,
            pub PRnewObj: __il::Gc<__il::Il2CppObject>,
            pub PRobjectA: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub PRprimitiveArray: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::PrimitiveArray>,
            pub PRisRegistered: bool,
            pub PRmemberData: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub PRsi: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
            pub PRnullCount: i32,
        }
        methods {
            inst fn Init();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
