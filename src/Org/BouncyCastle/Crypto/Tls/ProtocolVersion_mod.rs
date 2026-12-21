use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ProtocolVersion")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ProtocolVersion", feature = "Org+BouncyCastle+Crypto+Tls+ProtocolVersion")]
    class ProtocolVersion: __il::Il2CppObject {
        fields {
            pub version: i32,
            pub name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ProtocolVersion1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>) -> bool = "Equals";
            static fn Get(major: i32, minor: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            inst fn GetEquivalentTLSVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetUnknownVersion(major: i32, minor: i32, prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            inst fn IsEqualOrEarlierVersionOf(version: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>) -> bool;
            inst fn IsLaterVersionOf(version: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>) -> bool;
            ctor fn New(v: i32, name: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(v: i32, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_FullVersion() -> i32;
            inst fn get_IsDtls() -> bool;
            inst fn get_IsSsl() -> bool;
            inst fn get_IsTls() -> bool;
            inst fn get_MajorVersion() -> i32;
            inst fn get_MinorVersion() -> i32;
        }
    }
}
