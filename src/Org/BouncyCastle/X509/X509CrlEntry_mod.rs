use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509CrlEntry")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509CrlEntry", feature = "Org+BouncyCastle+X509+X509CrlEntry")]
    class X509CrlEntry: crate::Org::BouncyCastle::X509::X509ExtensionBase {
        fields {
            pub c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlEntry>,
            pub isIndirect: bool,
            pub previousCertificateIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub certificateIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub hashValueSet: bool,
            pub hashValue: i32,
        }
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetCertificateIssuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            ctor fn New_CrlEntry0(c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlEntry>);
            ctor fn New__cordl_bool_X509Name1(c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlEntry>, isIndirect: bool, previousCertificateIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_CrlEntry0(c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlEntry>) = ".ctor";
            inst fn _ctor__cordl_bool_X509Name1(c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlEntry>, isIndirect: bool, previousCertificateIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) = ".ctor";
            inst fn get_HasExtensions() -> bool;
            inst fn get_RevocationDate() -> crate::System::DateTime;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn loadCertificateIssuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
        }
    }
}
