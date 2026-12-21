use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+IndexField")]
cordl_type! {
    #[il2cpp("System.Data", "IndexField", feature = "System+Data+IndexField")]
    struct IndexField {
        fields {
            pub Column: __il::Gc<crate::System::Data::DataColumn>,
            pub IsDescending: bool,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(column: __il::Gc<crate::System::Data::DataColumn>, isDescending: bool) = ".ctor";
            static fn op_Equality(if1: crate::System::Data::IndexField, if2: crate::System::Data::IndexField) -> bool;
        }
    }
}
