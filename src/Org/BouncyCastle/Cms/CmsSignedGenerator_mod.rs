use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsSignedGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSignedGenerator", feature = "Org+BouncyCastle+Cms+CmsSignedGenerator")]
    class CmsSignedGenerator: __il::Il2CppObject {
        fields {
            pub _certs: __il::Gc<crate::System::Collections::IList>,
            pub _crls: __il::Gc<crate::System::Collections::IList>,
            pub _signers: __il::Gc<crate::System::Collections::IList>,
            pub _digests: __il::Gc<crate::System::Collections::IDictionary>,
            pub _useDerForCerts: bool,
            pub _useDerForCrls: bool,
            pub _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            inst fn AddAttributeCertificates(store: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>);
            inst fn AddCertificates(certStore: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>);
            inst fn AddCrls(crlStore: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>);
            virtual(6) fn AddSignerCallback(si: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>);
            inst fn AddSigners(signerStore: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformationStore>);
            virtual(5) fn GetAttributeSet(attr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            virtual(4) fn GetBaseParameters(contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, hash: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn GetGeneratedDigests() -> __il::Gc<crate::System::Collections::IDictionary>;
            static fn GetSignerIdentifier_Il2CppArray1(subjectKeyIdentifier: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier> = "GetSignerIdentifier";
            static fn GetSignerIdentifier_X509Certificate0(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier> = "GetSignerIdentifier";
            ctor fn New_0();
            ctor fn New_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn get_UseDerForCerts() -> bool;
            inst fn get_UseDerForCrls() -> bool;
            inst fn set_UseDerForCerts(value: bool);
            inst fn set_UseDerForCrls(value: bool);
        }
    }
}
