use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+Extensions+BasicConstraintsExtension")]
cordl_type! {
    #[il2cpp("Mono.Security.X509.Extensions", "BasicConstraintsExtension", feature = "Mono+Security+X509+Extensions+BasicConstraintsExtension")]
    class BasicConstraintsExtension: crate::Mono::Security::X509::X509Extension {
        fields {
            pub cA: bool,
            pub pathLenConstraint: i32,
        }
        methods {
            virtual(4) fn Decode();
            virtual(5) fn Encode();
            ctor fn New(extension: __il::Gc<crate::Mono::Security::X509::X509Extension>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(extension: __il::Gc<crate::Mono::Security::X509::X509Extension>) = ".ctor";
            inst fn get_CertificateAuthority() -> bool;
        }
    }
}
