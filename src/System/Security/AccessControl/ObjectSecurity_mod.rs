use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+ObjectSecurity")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "ObjectSecurity", feature = "System+Security+AccessControl+ObjectSecurity")]
    class ObjectSecurity: __il::Il2CppObject, contract = ObjectSecurity_Methods {
        fields {
            pub descriptor: __il::Gc<crate::System::Security::AccessControl::CommonSecurityDescriptor>,
            pub sections_modified: crate::System::Security::AccessControl::AccessControlSections,
            pub rw_lock: __il::Gc<crate::System::Threading::ReaderWriterLock>,
        }
        methods {
            abstract(4) fn AccessRuleFactory(identityReference: __il::Gc<crate::System::Security::Principal::IdentityReference>, accessMask: i32, isInherited: bool, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags, _cordl_type: crate::System::Security::AccessControl::AccessControlType) -> __il::Gc<crate::System::Security::AccessControl::AccessRule>;
            virtual(5) fn InternalAccessRuleFactory(ace: __il::Gc<crate::System::Security::AccessControl::QualifiedAce>, targetType: __il::Gc<crate::System::Type>, _cordl_type: crate::System::Security::AccessControl::AccessControlType) -> __il::Gc<crate::System::Security::AccessControl::AccessRule>;
            inst fn InternalGetAccessRules(includeExplicit: bool, includeInherited: bool, targetType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Security::AccessControl::AuthorizationRuleCollection>;
            ctor fn New_CommonSecurityDescriptor0(securityDescriptor: __il::Gc<crate::System::Security::AccessControl::CommonSecurityDescriptor>);
            ctor fn New__cordl_bool__cordl_bool1(isContainer: bool, isDS: bool);
            inst fn ReadLock();
            inst fn ReadUnlock();
            inst fn WriteLock();
            inst fn WriteUnlock();
            inst fn Writing();
            inst fn _ctor_CommonSecurityDescriptor0(securityDescriptor: __il::Gc<crate::System::Security::AccessControl::CommonSecurityDescriptor>) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool1(isContainer: bool, isDS: bool) = ".ctor";
            inst fn set_AccessControlSectionsModified(value: crate::System::Security::AccessControl::AccessControlSections);
        }
    }
}
