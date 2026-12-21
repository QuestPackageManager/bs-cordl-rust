use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+IdentityReference")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "IdentityReference", feature = "System+Security+Principal+IdentityReference")]
    class IdentityReference: __il::Il2CppObject {
        methods {
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn Translate(targetType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Security::Principal::IdentityReference>;
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: __il::Gc<crate::System::Security::Principal::IdentityReference>, right: __il::Gc<crate::System::Security::Principal::IdentityReference>) -> bool;
        }
    }
}
