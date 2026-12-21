use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Authenticode+AuthenticodeBase")]
cordl_type! {
    #[il2cpp("Mono.Security.Authenticode", "AuthenticodeBase", feature = "Mono+Security+Authenticode+AuthenticodeBase")]
    class AuthenticodeBase: __il::Il2CppObject {
        fields {
            pub fileblock: __il::Gc<__il::Il2CppArray<u8>>,
            pub fs: __il::Gc<crate::System::IO::Stream>,
            pub blockNo: i32,
            pub blockLength: i32,
            pub peOffset: i32,
            pub dirSecurityOffset: i32,
            pub dirSecuritySize: i32,
            pub coffSymbolTableOffset: i32,
            pub pe64: bool,
        }
        methods {
            inst fn Close();
            inst fn GetHash(hash: __il::Gc<crate::System::Security::Cryptography::HashAlgorithm>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetSecurityEntry() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn Open_Il2CppArray1(rawdata: __il::Gc<__il::Il2CppArray<u8>>) = "Open";
            inst fn Open_Il2CppString0(filename: __il::Gc<__il::Il2CppString>) = "Open";
            inst fn ProcessFirstBlock() -> i32;
            inst fn ReadFirstBlock();
            inst fn _ctor() = ".ctor";
            inst fn get_PEOffset() -> i32;
        }
    }
}
