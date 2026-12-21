use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+RawAcl")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "RawAcl", feature = "System+Security+AccessControl+RawAcl")]
    class RawAcl: crate::System::Security::AccessControl::GenericAcl {
        fields {
            pub revision: u8,
            pub list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Security::AccessControl::GenericAce>>>,
        }
        methods {
            inst fn InsertAce(index: i32, ace: __il::Gc<crate::System::Security::AccessControl::GenericAce>);
            ctor fn New(revision: u8, capacity: i32);
            inst fn RemoveAce(index: i32);
            inst fn _ctor(revision: u8, capacity: i32) = ".ctor";
            virtual(9) fn get_Count() -> i32;
            virtual(10) fn get_Item(index: i32) -> __il::Gc<crate::System::Security::AccessControl::GenericAce>;
            virtual(11) fn set_Item(index: i32, value: __il::Gc<crate::System::Security::AccessControl::GenericAce>);
        }
    }
}
