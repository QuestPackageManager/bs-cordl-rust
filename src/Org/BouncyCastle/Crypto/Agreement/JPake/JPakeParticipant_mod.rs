use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+JPake+JPakeParticipant")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.JPake", "JPakeParticipant", feature = "Org+BouncyCastle+Crypto+Agreement+JPake+JPakeParticipant")]
    class JPakeParticipant: __il::Il2CppObject {
        fields {
            pub participantId: __il::Gc<__il::Il2CppString>,
            pub password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub partnerParticipantId: __il::Gc<__il::Il2CppString>,
            pub x1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub x2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub gx1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub gx2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub gx3: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub gx4: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub state: i32,
        }
        methods {
            virtual(9) fn CalculateKeyingMaterial() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(5) fn CreateRound1PayloadToSend() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::JPake::JPakeRound1Payload>;
            virtual(7) fn CreateRound2PayloadToSend() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::JPake::JPakeRound2Payload>;
            virtual(10) fn CreateRound3PayloadToSend(keyingMaterial: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::JPake::JPakeRound3Payload>;
            ctor fn New_Il2CppString_Il2CppArray0(participantId: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>);
            ctor fn New_JPakePrimeOrderGroup1(participantId: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, group: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::JPake::JPakePrimeOrderGroup>);
            ctor fn New_JPakePrimeOrderGroup_IDigest_SecureRandom2(participantId: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, group: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::JPake::JPakePrimeOrderGroup>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            virtual(6) fn ValidateRound1PayloadReceived(round1PayloadReceived: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::JPake::JPakeRound1Payload>);
            virtual(8) fn ValidateRound2PayloadReceived(round2PayloadReceived: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::JPake::JPakeRound2Payload>);
            virtual(11) fn ValidateRound3PayloadReceived(round3PayloadReceived: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::JPake::JPakeRound3Payload>, keyingMaterial: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor_Il2CppString_Il2CppArray0(participantId: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = ".ctor";
            inst fn _ctor_JPakePrimeOrderGroup1(participantId: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, group: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::JPake::JPakePrimeOrderGroup>) = ".ctor";
            inst fn _ctor_JPakePrimeOrderGroup_IDigest_SecureRandom2(participantId: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, group: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::JPake::JPakePrimeOrderGroup>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            virtual(4) fn get_State() -> i32;
        }
    }
}
