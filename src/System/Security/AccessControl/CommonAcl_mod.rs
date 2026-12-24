use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+CommonAcl")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "CommonAcl", feature = "System+Security+AccessControl+CommonAcl")]
    class CommonAcl: crate::System::Security::AccessControl::GenericAcl, contract = CommonAcl_Methods {
        fields {
            pub is_aefa: bool,
            pub is_canonical: bool,
            pub is_container: bool,
            pub is_ds: bool,
            pub raw_acl: __il::Gc<crate::System::Security::AccessControl::RawAcl>,
        }
        types {
            #[cfg(feature = "System+Security+AccessControl+CommonAcl+RemoveAcesCallback_1")]
            pub RemoveAcesCallback_1<T> = crate::System::Security::AccessControl::CommonAcl_RemoveAcesCallback_1<T>;
        }
        methods {
            inst fn AddAceGetQualifiedAce(aceQualifier: crate::System::Security::AccessControl::AceQualifier, sid: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, accessMask: i32, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags, auditFlags: crate::System::Security::AccessControl::AuditFlags) -> __il::Gc<crate::System::Security::AccessControl::QualifiedAce>;
            inst fn AddAce_AceQualifier_SecurityIdentifier_i32_InheritanceFlags_PropagationFlags_AuditFlags0(aceQualifier: crate::System::Security::AccessControl::AceQualifier, sid: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, accessMask: i32, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags, auditFlags: crate::System::Security::AccessControl::AuditFlags) = "AddAce";
            inst fn AddAce_QualifiedAce1(newAce: __il::Gc<crate::System::Security::AccessControl::QualifiedAce>) = "AddAce";
            abstract(14) fn ApplyCanonicalSortToExplicitAces_0() = "ApplyCanonicalSortToExplicitAces";
            inst fn ApplyCanonicalSortToExplicitAces_i32_i32_1(start: i32, count: i32) = "ApplyCanonicalSortToExplicitAces";
            inst fn CanonicalizeAndClearAefa();
            static fn CopyAce(ace: __il::Gc<crate::System::Security::AccessControl::GenericAce>) -> __il::Gc<crate::System::Security::AccessControl::GenericAce>;
            inst fn GetAceFlags(inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags, auditFlags: crate::System::Security::AccessControl::AuditFlags) -> crate::System::Security::AccessControl::AceFlags;
            abstract(15) fn GetAceInsertPosition(aceQualifier: crate::System::Security::AccessControl::AceQualifier) -> i32;
            inst fn GetCanonicalExplicitAceCount() -> i32;
            inst fn GetCanonicalExplicitDenyAceCount() -> i32;
            static fn GetObjectAceTypeGuids(ace: __il::Gc<crate::System::Security::AccessControl::ObjectAce>, _cordl_type: __il::ByRefMut<crate::System::Guid>, inheritedType: __il::ByRefMut<crate::System::Guid>);
            inst fn Init(isContainer: bool, isDS: bool, rawAcl: __il::Gc<crate::System::Security::AccessControl::RawAcl>);
            virtual(13) fn IsAceMeaningless(ace: __il::Gc<crate::System::Security::AccessControl::GenericAce>) -> bool;
            inst fn MergeExplicitAcePair(ace1: __il::Gc<crate::System::Security::AccessControl::GenericAce>, ace2: __il::Gc<crate::System::Security::AccessControl::GenericAce>) -> __il::Gc<crate::System::Security::AccessControl::GenericAce>;
            inst fn MergeExplicitAces();
            ctor fn New_i32_1(isContainer: bool, isDS: bool, capacity: i32);
            ctor fn New_u8_i32_0(isContainer: bool, isDS: bool, revision: u8, capacity: i32);
            inst fn RemoveAces<T>(callback: __il::Gc<crate::System::Security::AccessControl::CommonAcl_RemoveAcesCallback_1<T>>);
            inst fn RequireCanonicity();
            inst fn TestCanonicity() -> bool;
            inst fn _ctor_i32_1(isContainer: bool, isDS: bool, capacity: i32) = ".ctor";
            inst fn _ctor_u8_i32_0(isContainer: bool, isDS: bool, revision: u8, capacity: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsCanonical() -> bool;
            inst fn get_IsContainer() -> bool;
            inst fn get_IsDS() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Security::AccessControl::GenericAce>;
            inst fn set_IsAefa(value: bool);
            inst fn set_Item(index: i32, value: __il::Gc<crate::System::Security::AccessControl::GenericAce>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Security+AccessControl+CommonAcl+RemoveAcesCallback_1")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "CommonAcl/RemoveAcesCallback`1", feature = "System+Security+AccessControl+CommonAcl+RemoveAcesCallback_1")]
    class CommonAcl_RemoveAcesCallback_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ace: T) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
