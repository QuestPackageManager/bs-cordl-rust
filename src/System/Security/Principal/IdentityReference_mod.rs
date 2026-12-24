use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+IdentityReference")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "IdentityReference", feature = "System+Security+Principal+IdentityReference")]
    class IdentityReference: __il::Il2CppObject, contract = IdentityReference_Methods {
        methods {
            abstract(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            abstract(2) fn GetHashCode() -> i32;
            ctor fn New();
            abstract(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            abstract(5) fn Translate(targetType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Security::Principal::IdentityReference>;
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: __il::Gc<crate::System::Security::Principal::IdentityReference>, right: __il::Gc<crate::System::Security::Principal::IdentityReference>) -> bool;
        }
    }
}
