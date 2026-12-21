use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+EncryptedKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "EncryptedKey", feature = "Org+BouncyCastle+Asn1+Crmf+EncryptedKey")]
    class EncryptedKey: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub envelopedData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EnvelopedData>,
            pub encryptedValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>,
        }
        methods {
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedKey>;
            ctor fn New_EncryptedValue1(encryptedValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>);
            ctor fn New_EnvelopedData0(envelopedData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EnvelopedData>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_EncryptedValue1(encryptedValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>) = ".ctor";
            inst fn _ctor_EnvelopedData0(envelopedData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EnvelopedData>) = ".ctor";
            virtual(6) fn get_IsEncryptedValue() -> bool;
            virtual(7) fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
