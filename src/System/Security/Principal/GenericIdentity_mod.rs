use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+GenericIdentity")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "GenericIdentity", feature = "System+Security+Principal+GenericIdentity")]
    class GenericIdentity: crate::System::Security::Claims::ClaimsIdentity {
        fields {
            pub m_name: __il::Gc<__il::Il2CppString>,
            pub m_type: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddNameClaim();
            virtual(9) fn Clone() -> __il::Gc<crate::System::Security::Claims::ClaimsIdentity>;
            ctor fn New_1();
            ctor fn New_GenericIdentity2(identity: __il::Gc<crate::System::Security::Principal::GenericIdentity>);
            ctor fn New_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_GenericIdentity2(identity: __il::Gc<crate::System::Security::Principal::GenericIdentity>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(6) fn get_AuthenticationType() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Claims() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::Claim>>>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
