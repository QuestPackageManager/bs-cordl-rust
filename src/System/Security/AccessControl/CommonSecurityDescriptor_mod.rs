use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+CommonSecurityDescriptor")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "CommonSecurityDescriptor", feature = "System+Security+AccessControl+CommonSecurityDescriptor")]
    class CommonSecurityDescriptor: crate::System::Security::AccessControl::GenericSecurityDescriptor {
        fields {
            pub is_container: bool,
            pub is_ds: bool,
            pub flags: crate::System::Security::AccessControl::ControlFlags,
            pub owner: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>,
            pub group: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>,
            pub system_acl: __il::Gc<crate::System::Security::AccessControl::SystemAcl>,
            pub discretionary_acl: __il::Gc<crate::System::Security::AccessControl::DiscretionaryAcl>,
        }
        methods {
            inst fn CheckAclConsistency(acl: __il::Gc<crate::System::Security::AccessControl::CommonAcl>);
            inst fn Init(isContainer: bool, isDS: bool, flags: crate::System::Security::AccessControl::ControlFlags, owner: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, group: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, systemAcl: __il::Gc<crate::System::Security::AccessControl::SystemAcl>, discretionaryAcl: __il::Gc<crate::System::Security::AccessControl::DiscretionaryAcl>);
            ctor fn New(isContainer: bool, isDS: bool, flags: crate::System::Security::AccessControl::ControlFlags, owner: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, group: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, systemAcl: __il::Gc<crate::System::Security::AccessControl::SystemAcl>, discretionaryAcl: __il::Gc<crate::System::Security::AccessControl::DiscretionaryAcl>);
            inst fn _ctor(isContainer: bool, isDS: bool, flags: crate::System::Security::AccessControl::ControlFlags, owner: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, group: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, systemAcl: __il::Gc<crate::System::Security::AccessControl::SystemAcl>, discretionaryAcl: __il::Gc<crate::System::Security::AccessControl::DiscretionaryAcl>) = ".ctor";
            inst fn get_DiscretionaryAcl() -> __il::Gc<crate::System::Security::AccessControl::DiscretionaryAcl>;
            inst fn get_IsContainer() -> bool;
            inst fn get_IsDS() -> bool;
            inst fn set_DiscretionaryAcl(value: __il::Gc<crate::System::Security::AccessControl::DiscretionaryAcl>);
            virtual(4) fn set_Group(value: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>);
            virtual(5) fn set_Owner(value: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>);
            inst fn set_SystemAcl(value: __il::Gc<crate::System::Security::AccessControl::SystemAcl>);
        }
    }
}
