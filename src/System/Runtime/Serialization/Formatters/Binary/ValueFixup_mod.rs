use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ValueFixup")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ValueFixup", feature = "System+Runtime+Serialization+Formatters+Binary+ValueFixup")]
    class ValueFixup: __il::Il2CppObject {
        fields {
            pub valueFixupEnum: crate::System::Runtime::Serialization::Formatters::Binary::ValueFixupEnum,
            pub arrayObj: __il::Gc<crate::System::Array>,
            pub indexMap: __il::Gc<__il::Il2CppArray<i32>>,
            pub header: __il::Gc<__il::Il2CppObject>,
            pub memberObject: __il::Gc<__il::Il2CppObject>,
            pub objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo>,
            pub memberName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Fixup(record: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>, parent: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            ctor fn New_Array_Il2CppArray0(arrayObj: __il::Gc<crate::System::Array>, indexMap: __il::Gc<__il::Il2CppArray<i32>>);
            ctor fn New_Il2CppObject_Il2CppString_ReadObjectInfo1(memberObject: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo>);
            inst fn _ctor_Array_Il2CppArray0(arrayObj: __il::Gc<crate::System::Array>, indexMap: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
            inst fn _ctor_Il2CppObject_Il2CppString_ReadObjectInfo1(memberObject: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo>) = ".ctor";
        }
    }
}
