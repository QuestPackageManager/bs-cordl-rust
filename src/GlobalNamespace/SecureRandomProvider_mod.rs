use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SecureRandomProvider")]
cordl_type! {
    #[il2cpp("", "SecureRandomProvider", feature = "SecureRandomProvider")]
    class SecureRandomProvider: __il::Il2CppObject {
        types {
            #[cfg(feature = "SecureRandomProvider+SecureRandomState")]
            pub SecureRandomState = crate::GlobalNamespace::SecureRandomProvider_SecureRandomState;
        }
        methods {
            static fn GetByte() -> u8;
            static fn GetBytes_Il2CppArray2(buffer: __il::Gc<__il::Il2CppArray<u8>>) = "GetBytes";
            static fn GetBytes_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = "GetBytes";
            static fn GetBytes_i32_0(length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
        }
    }
}
#[cfg(feature = "cordl_class_SecureRandomProvider+SecureRandomState")]
cordl_type! {
    #[il2cpp("", "SecureRandomProvider/SecureRandomState", feature = "SecureRandomProvider+SecureRandomState")]
    class SecureRandomProvider_SecureRandomState: __il::Il2CppObject {
        fields {
            pub _random: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>,
            pub _randomBuffer0: __il::Gc<__il::Il2CppArray<u8>>,
            pub _randomBuffer1: __il::Gc<__il::Il2CppArray<u8>>,
            pub _index: i32,
        }
        consts {
            kBufferSize: i32 = 16384i32;
        }
        methods {
            inst fn FillBuffer();
            inst fn GetByte() -> u8;
            inst fn GetBytes(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
