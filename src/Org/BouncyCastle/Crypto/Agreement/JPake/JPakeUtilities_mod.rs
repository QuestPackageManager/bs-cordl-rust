use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+JPake+JPakeUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.JPake", "JPakeUtilities", feature = "Org+BouncyCastle+Crypto+Agreement+JPake+JPakeUtilities")]
    class JPakeUtilities: __il::Il2CppObject, contract = JPakeUtilities_Methods {
        methods {
            static fn CalculateA(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gA: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x2s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateGA(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx3: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx4: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateGx(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateHashForZeroKnowledgeProof(g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gr: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, participantId: __il::Gc<__il::Il2CppString>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateKeyingMaterial(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx4: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, B: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateMacKey(keyingMaterial: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CalculateMacTag(participantId: __il::Gc<__il::Il2CppString>, partnerParticipantId: __il::Gc<__il::Il2CppString>, gx1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx3: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx4: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, keyingMaterial: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateS(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateX2s(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateZeroKnowledgeProof(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, participantId: __il::Gc<__il::Il2CppString>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            static fn GenerateX1(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn GenerateX2(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn IntToByteArray(value: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            static fn UpdateDigestIncludingSize_BigInteger0(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, bigInteger: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = "UpdateDigestIncludingSize";
            static fn UpdateDigestIncludingSize_Il2CppArray2(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, bytes: __il::Gc<__il::Il2CppArray<u8>>) = "UpdateDigestIncludingSize";
            static fn UpdateDigestIncludingSize_Il2CppString1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, str: __il::Gc<__il::Il2CppString>) = "UpdateDigestIncludingSize";
            static fn UpdateDigest_BigInteger0(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, bigInteger: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = "UpdateDigest";
            static fn UpdateDigest_Il2CppArray2(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, bytes: __il::Gc<__il::Il2CppArray<u8>>) = "UpdateDigest";
            static fn UpdateDigest_Il2CppString1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, str: __il::Gc<__il::Il2CppString>) = "UpdateDigest";
            static fn UpdateMac_BigInteger0(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, bigInteger: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = "UpdateMac";
            static fn UpdateMac_Il2CppArray2(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, bytes: __il::Gc<__il::Il2CppArray<u8>>) = "UpdateMac";
            static fn UpdateMac_Il2CppString1(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, str: __il::Gc<__il::Il2CppString>) = "UpdateMac";
            static fn ValidateGa(ga: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            static fn ValidateGx4(gx4: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            static fn ValidateMacTag(participantId: __il::Gc<__il::Il2CppString>, partnerParticipantId: __il::Gc<__il::Il2CppString>, gx1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx3: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx4: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, keyingMaterial: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, partnerMacTag: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            static fn ValidateNotNull(obj: __il::Gc<__il::Il2CppObject>, description: __il::Gc<__il::Il2CppString>);
            static fn ValidateParticipantIdsDiffer(participantId1: __il::Gc<__il::Il2CppString>, participantId2: __il::Gc<__il::Il2CppString>);
            static fn ValidateParticipantIdsEqual(expectedParticipantId: __il::Gc<__il::Il2CppString>, actualParticipantId: __il::Gc<__il::Il2CppString>);
            static fn ValidateZeroKnowledgeProof(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, zeroKnowledgeProof: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, participantId: __il::Gc<__il::Il2CppString>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn _ctor() = ".ctor";
        }
    }
}
