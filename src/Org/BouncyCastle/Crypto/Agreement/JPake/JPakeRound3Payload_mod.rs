use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+JPake+JPakeRound3Payload")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.JPake", "JPakeRound3Payload", feature = "Org+BouncyCastle+Crypto+Agreement+JPake+JPakeRound3Payload")]
    class JPakeRound3Payload: __il::Il2CppObject {
        fields {
            pub participantId: __il::Gc<__il::Il2CppString>,
            pub macTag: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            ctor fn New(participantId: __il::Gc<__il::Il2CppString>, magTag: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor(participantId: __il::Gc<__il::Il2CppString>, magTag: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            virtual(5) fn get_MacTag() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(4) fn get_ParticipantId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
