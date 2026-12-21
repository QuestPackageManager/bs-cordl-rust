use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+JPake+JPakeRound2Payload")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.JPake", "JPakeRound2Payload", feature = "Org+BouncyCastle+Crypto+Agreement+JPake+JPakeRound2Payload")]
    class JPakeRound2Payload: __il::Il2CppObject {
        fields {
            pub participantId: __il::Gc<__il::Il2CppString>,
            pub a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub knowledgeProofForX2s: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>,
        }
        methods {
            ctor fn New(participantId: __il::Gc<__il::Il2CppString>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, knowledgeProofForX2s: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>);
            inst fn _ctor(participantId: __il::Gc<__il::Il2CppString>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, knowledgeProofForX2s: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>) = ".ctor";
            virtual(5) fn get_A() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn get_KnowledgeProofForX2s() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            virtual(4) fn get_ParticipantId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
