use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+KeyAgreeRecipientInformation")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "KeyAgreeRecipientInformation", feature = "Org+BouncyCastle+Cms+KeyAgreeRecipientInformation")]
    class KeyAgreeRecipientInformation: crate::Org::BouncyCastle::Cms::RecipientInformation {
        fields {
            pub info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientInfo>,
            pub encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            inst fn CalculateAgreedWrapKey(wrapAlg: __il::Gc<__il::Il2CppString>, senderPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, receiverPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            virtual(4) fn GetContentStream(key: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>;
            inst fn GetPublicKeyFromOriginatorID(origID: __il::Gc<crate::Org::BouncyCastle::Cms::OriginatorID>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            inst fn GetPublicKeyFromOriginatorPublicKey(receiverPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, originatorPublicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            inst fn GetSenderPublicKey(receiverPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, originator: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorIdentifierOrKey>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            inst fn GetSessionKey(receiverPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            ctor fn New(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientInfo>, rid: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientID>, encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>);
            static fn ReadRecipientInfo(infos: __il::Gc<crate::System::Collections::IList>, info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientInfo>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>);
            inst fn UnwrapSessionKey(wrapAlg: __il::Gc<__il::Il2CppString>, agreedKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            inst fn _ctor(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientInfo>, rid: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientID>, encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>) = ".ctor";
        }
    }
}
