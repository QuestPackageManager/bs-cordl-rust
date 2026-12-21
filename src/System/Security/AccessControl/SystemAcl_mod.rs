use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+SystemAcl")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "SystemAcl", feature = "System+Security+AccessControl+SystemAcl")]
    class SystemAcl: crate::System::Security::AccessControl::CommonAcl {
        methods {
            virtual(14) fn ApplyCanonicalSortToExplicitAces();
            virtual(15) fn GetAceInsertPosition(aceQualifier: crate::System::Security::AccessControl::AceQualifier) -> i32;
        }
    }
}
