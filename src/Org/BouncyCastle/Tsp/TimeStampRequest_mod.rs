use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TimeStampRequest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TimeStampRequest", feature = "Org+BouncyCastle+Tsp+TimeStampRequest")]
    class TimeStampRequest: crate::Org::BouncyCastle::X509::X509ExtensionBase {
        fields {
            pub req: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TimeStampReq>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(14) fn GetExtension(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extension>;
            virtual(15) fn GetExtensionOids() -> __il::Gc<crate::System::Collections::IList>;
            inst fn GetMessageImprintDigest() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            ctor fn New_Asn1InputStream3(str: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>);
            ctor fn New_Il2CppArray1(req: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream2(input: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_TimeStampReq0(req: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TimeStampReq>);
            inst fn Validate(algorithms: __il::Gc<crate::System::Collections::IList>, policies: __il::Gc<crate::System::Collections::IList>, extensions: __il::Gc<crate::System::Collections::IList>);
            inst fn _ctor_Asn1InputStream3(str: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>) = ".ctor";
            inst fn _ctor_Il2CppArray1(req: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream2(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_TimeStampReq0(req: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TimeStampReq>) = ".ctor";
            inst fn get_CertReq() -> bool;
            inst fn get_Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            virtual(13) fn get_HasExtensions() -> bool;
            inst fn get_MessageImprintAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Nonce() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_ReqPolicy() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> i32;
        }
    }
}
