use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ICertificatePolicy")]
cordl_type! {
    #[il2cpp("System.Net", "ICertificatePolicy", feature = "System+Net+ICertificatePolicy")]
    interface ICertificatePolicy, contract = ICertificatePolicy_Methods {
        methods {
            virtual(0) fn CheckValidationResult(srvPoint: __il::Gc<crate::System::Net::ServicePoint>, certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, request: __il::Gc<crate::System::Net::WebRequest>, certificateProblem: i32) -> bool;
        }
    }
}
