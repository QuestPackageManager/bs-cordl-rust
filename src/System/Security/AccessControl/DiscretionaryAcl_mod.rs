use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+DiscretionaryAcl")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "DiscretionaryAcl", feature = "System+Security+AccessControl+DiscretionaryAcl")]
    class DiscretionaryAcl: crate::System::Security::AccessControl::CommonAcl {
        methods {
            inst fn AddAccess(accessType: crate::System::Security::AccessControl::AccessControlType, sid: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, accessMask: i32, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags);
            virtual(14) fn ApplyCanonicalSortToExplicitAces();
            virtual(15) fn GetAceInsertPosition(aceQualifier: crate::System::Security::AccessControl::AceQualifier) -> i32;
            static fn GetAceQualifier(accessType: crate::System::Security::AccessControl::AccessControlType) -> crate::System::Security::AccessControl::AceQualifier;
            virtual(13) fn IsAceMeaningless(ace: __il::Gc<crate::System::Security::AccessControl::GenericAce>) -> bool;
            ctor fn New(isContainer: bool, isDS: bool, capacity: i32);
            inst fn _ctor(isContainer: bool, isDS: bool, capacity: i32) = ".ctor";
        }
    }
}
