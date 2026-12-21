use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+JPake+JPakeRound1Payload")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.JPake", "JPakeRound1Payload", feature = "Org+BouncyCastle+Crypto+Agreement+JPake+JPakeRound1Payload")]
    class JPakeRound1Payload: __il::Il2CppObject {
        fields {
            pub participantId: __il::Gc<__il::Il2CppString>,
            pub gx1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub gx2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub knowledgeProofForX1: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>,
            pub knowledgeProofForX2: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>,
        }
        methods {
            ctor fn New(participantId: __il::Gc<__il::Il2CppString>, gx1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, knowledgeProofForX1: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, knowledgeProofForX2: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>);
            inst fn _ctor(participantId: __il::Gc<__il::Il2CppString>, gx1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, gx2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, knowledgeProofForX1: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, knowledgeProofForX2: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>) = ".ctor";
            virtual(5) fn get_Gx1() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn get_Gx2() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(7) fn get_KnowledgeProofForX1() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            virtual(8) fn get_KnowledgeProofForX2() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            virtual(4) fn get_ParticipantId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
