use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+NameInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "NameInfo", feature = "System+Runtime+Serialization+Formatters+Binary+NameInfo")]
    class NameInfo: __il::Il2CppObject {
        fields {
            pub NIFullName: __il::Gc<__il::Il2CppString>,
            pub NIobjectId: i64,
            pub NIassemId: i64,
            pub NIprimitiveTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE,
            pub NItype: __il::Gc<crate::System::Type>,
            pub NIisSealed: bool,
            pub NIisArray: bool,
            pub NIisArrayItem: bool,
            pub NItransmitTypeOnObject: bool,
            pub NItransmitTypeOnMember: bool,
            pub NIisParentTypeOnObject: bool,
            pub NIarrayEnum: crate::System::Runtime::Serialization::Formatters::Binary::InternalArrayTypeE,
            pub NIsealedStatusChecked: bool,
        }
        methods {
            inst fn Init();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_IsSealed() -> bool;
            inst fn get_NIname() -> __il::Gc<__il::Il2CppString>;
            inst fn set_NIname(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
