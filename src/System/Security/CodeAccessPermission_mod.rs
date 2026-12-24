use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+CodeAccessPermission")]
cordl_type! {
    #[il2cpp("System.Security", "CodeAccessPermission", feature = "System+Security+CodeAccessPermission")]
    class CodeAccessPermission: __il::Il2CppObject, contract = CodeAccessPermission_Methods {
        implements {
            crate::System::Security::IPermission,
            crate::System::Security::ISecurityEncodable,
        }
        methods {
            static fn CheckPermissionState(state: crate::System::Security::Permissions::PermissionState, allowUnrestricted: bool) -> crate::System::Security::Permissions::PermissionState;
            inst fn Demand();
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            abstract(8) fn IsSubsetOf(target: __il::Gc<crate::System::Security::IPermission>) -> bool;
            ctor fn New();
            inst fn System_Security_IPermission_Demand() = "System.Security.IPermission.Demand";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            abstract(9) fn ToXml() -> __il::Gc<crate::System::Security::SecurityElement>;
            inst fn _ctor() = ".ctor";
        }
    }
}
