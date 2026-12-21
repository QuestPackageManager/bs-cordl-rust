use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+NTAccount")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "NTAccount", feature = "System+Security+Principal+NTAccount")]
    class NTAccount: crate::System::Security::Principal::IdentityReference {
        fields {
            pub _value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn Translate(targetType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Security::Principal::IdentityReference>;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(4) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: __il::Gc<crate::System::Security::Principal::NTAccount>, right: __il::Gc<crate::System::Security::Principal::NTAccount>) -> bool;
        }
    }
}
