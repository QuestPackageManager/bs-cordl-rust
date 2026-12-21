use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+SXprUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "SXprUtilities", feature = "Org+BouncyCastle+Bcpg+OpenPgp+SXprUtilities")]
    class SXprUtilities: __il::Il2CppObject {
        types {
            #[cfg(feature = "Org+BouncyCastle+Bcpg+OpenPgp+SXprUtilities+MyS2k")]
            pub MyS2k = crate::Org::BouncyCastle::Bcpg::OpenPgp::SXprUtilities_MyS2k;
        }
        methods {
            ctor fn New();
            static fn ParseS2k(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>;
            static fn ReadBytes(input: __il::Gc<crate::System::IO::Stream>, ch: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ReadLength(input: __il::Gc<crate::System::IO::Stream>, ch: i32) -> i32;
            static fn ReadString(input: __il::Gc<crate::System::IO::Stream>, ch: i32) -> __il::Gc<__il::Il2CppString>;
            static fn SkipCloseParenthesis(input: __il::Gc<crate::System::IO::Stream>);
            static fn SkipOpenParenthesis(input: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+SXprUtilities+MyS2k")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "SXprUtilities/MyS2k", feature = "Org+BouncyCastle+Bcpg+OpenPgp+SXprUtilities+MyS2k")]
    class SXprUtilities_MyS2k: crate::Org::BouncyCastle::Bcpg::S2k {
        fields {
            pub mIterationCount64: i64,
        }
        methods {
            ctor fn New(algorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, iv: __il::Gc<__il::Il2CppArray<u8>>, iterationCount64: i64);
            inst fn _ctor(algorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, iv: __il::Gc<__il::Il2CppArray<u8>>, iterationCount64: i64) = ".ctor";
            virtual(9) fn get_IterationCount() -> i64;
        }
    }
}
