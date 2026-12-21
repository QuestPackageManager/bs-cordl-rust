use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateImplCollection"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509CertificateImplCollection", feature = "System+Security+Cryptography+X509Certificates+X509CertificateImplCollection")]
    class X509CertificateImplCollection: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>>>,
        }
        methods {
            inst fn Add(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>, takeOwnership: bool);
            inst fn Clone() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImplCollection>;
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            ctor fn New_0();
            ctor fn New_X509CertificateImplCollection1(other: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImplCollection>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_X509CertificateImplCollection1(other: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImplCollection>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>;
        }
    }
}
