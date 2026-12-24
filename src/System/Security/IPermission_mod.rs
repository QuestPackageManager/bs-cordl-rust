use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+IPermission")]
cordl_type! {
    #[il2cpp("System.Security", "IPermission", feature = "System+Security+IPermission")]
    interface IPermission, contract = IPermission_Methods {
        implements {
            crate::System::Security::ISecurityEncodable,
        }
        methods {
            virtual(0) fn Demand();
            virtual(1) fn IsSubsetOf(target: __il::Gc<crate::System::Security::IPermission>) -> bool;
        }
    }
}
