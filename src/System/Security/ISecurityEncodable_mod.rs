use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+ISecurityEncodable")]
cordl_type! {
    #[il2cpp("System.Security", "ISecurityEncodable", feature = "System+Security+ISecurityEncodable")]
    interface ISecurityEncodable, contract = ISecurityEncodable_Methods {
        methods {
            virtual(0) fn ToXml() -> __il::Gc<crate::System::Security::SecurityElement>;
        }
    }
}
